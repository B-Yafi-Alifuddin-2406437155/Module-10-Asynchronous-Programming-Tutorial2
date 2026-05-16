use futures_util::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), tokio_websockets::Error> {
    let (mut ws_stream, _) =
        ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
            .connect()
            .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            println!("Yafi's Computer - From server: {}", text);
                        }
                    }
                    Some(Err(e)) => {
                        println!("Error: {e}");
                        break;
                    }
                    None => {
                        println!("Server disconnected.");
                        break;
                    }
                }
            }
            line = stdin.next_line() => {
                match line {
                    Ok(Some(text)) => {
                        let _ = ws_stream.send(Message::text(text)).await;
                    }
                    Ok(None) | Err(_) => break,
                }
            }
        }
    }
    Ok(())
}