use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use std::error::Error;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{Sender, channel};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: Sender<String>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let _ = ws_stream.send(Message::text("Welcome to chat! Type a message")).await;

    let mut bcast_rx = bcast_tx.subscribe();

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            println!("From client {addr}: \"{text}\" ");
                            let _ = bcast_tx.send(format!("{addr}: {text}"));
                        }
                    }
                    Some(Err(e)) => {
                        println!("Error from {addr}: {e}");
                        break;
                    }
                    None => break,
                }
            }
            msg = bcast_rx.recv() => {
                match msg {
                    Ok(text) => {
                        let _ = ws_stream.send(Message::text(text)).await;
                    }
                    Err(_) => break,
                }
            }
        }
    }   
    println!("Client {addr} disconnected");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = channel(16);

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from Yafi's Computer {addr}");
        let bcast_tx = bcast_tx.clone();
        tokio::spawn(async move {
            match ServerBuilder::new().accept(socket).await {
                Ok((_req, ws_stream)) => {
                    let _ = handle_connection(addr, ws_stream, bcast_tx).await;
                }
                Err(e) => {
                    println!("Failed to accept websocket connection: {e}");
                }
            }
        });
    }
}