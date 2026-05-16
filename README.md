# Module 10 - Asynchronous Programming - Tutorial 2

## Experiment 2.1: Original Code of Broadcast Chat

**Execution Result Port 2000:**
![Execution Result](execution_result_2000.png)

**How to run it:**
1. Buka satu terminal dan jalankan server dengan perintah `cargo run --bin server`.
2. Buka beberapa terminal lain (misal 3 terminal) dan jalankan client di masing-masing terminal dengan perintah `cargo run --bin client`.

**What happens when you type some text:**
Ketika kita mengetikkan pesan di salah satu terminal client dan menekan Enter, *client* tersebut akan menangkap input secara asinkron dari standard input (`stdin`) dan mengirimkannya ke *server* melalui WebSocket Stream. 
*Server* yang terus mendengarkan (*listen*) melalui `tokio::select!` akan menerima pesan tersebut dan meneruskannya (mengirimkan) ke *broadcast channel*. Karena semua client yang terhubung telah di-subscribe ke *channel* ini (melalui `bcast_rx`), *server* akan mem-broadcast pesan tersebut kembali ke semua koneksi WebSocket client yang aktif. Akhirnya, pesan tersebut akan tercetak di layar masing-masing terminal client (termasuk terminal milik pengirim itu sendiri).

## Experiment 2.2: Modifying the websocket port

**Execution Result Port 8080:**
![Execution Result](execution_result_8080.png)

**Explanation:**
Untuk mengubah port menjadi 8080, ada dua file yang harus dimodifikasi karena koneksi WebSocket melibatkan dua sisi (Client dan Server):
1. **Server (`src/bin/server.rs`)**: Saya memodifikasi port pada bagian *TCP Listener binding* menjadi `TcpListener::bind("127.0.0.1:8080").await?`.
2. **Client (`src/bin/client.rs`)**: Saya memodifikasi port pada bagian *Client Builder URI* menjadi `Uri::from_static("ws://127.0.0.1:8080")`.

**Is it also using the same websocket protocol? Where is it defined?**
Ya, program tetap menggunakan protokol WebSocket yang sama. 
* Pada sisi **Client**, protokol ini didefinisikan secara eksplisit di dalam *string* URI koneksinya, yaitu menggunakan skema `ws://` (menandakan WebSocket) pada `"ws://127.0.0.1:8080"`.
* Pada sisi **Server**, server pada awalnya mendengarkan koneksi TCP biasa (`TcpListener`). Namun, koneksi raw TCP tersebut kemudian di- *upgrade* dan dibungkus menjadi protokol WebSocket menggunakan method `ServerBuilder::new().accept(socket).await` yang disediakan oleh *crate* `tokio_websockets`.

## Experiment 2.3: Small changes. Add some information to client

**Execution Result:**
![small changes](small_changes.png)

**Explanation of Modifications:**
Untuk memunculkan informasi IP dan Port pengirim di setiap pesan serta pesan selamat datang, saya memodifikasi kedua sisi aplikasi (Server dan Client):

1. **Di `src/bin/server.rs`:** Saya menambahkan baris `ws_stream.send(Message::text("Welcome to chat!..."))` tepat sebelum `loop` di dalam `handle_connection`. Ini dilakukan di server karena serverlah yang mengetahui kapan sebuah koneksi baru TCP di-*establish*.
   Selain itu, saya memodifikasi bagian saat pesan di-broadcast. Alih-alih hanya mengirim `text` mentah, saya mengubahnya menjadi `format!("{addr}: {text}")`. Hal ini dilakukan di sisi server karena server memegang data koneksi `addr` (IP & Port) dari masing-masing *client* yang mengirim pesan.
   
2. **Di `src/bin/client.rs`:**
   Saya memodifikasi format `println!` pada bagian penerimaan pesan WebSocket. Saya menambahkan *prefix* `"Yafi's Computer - From server: "` sebelum teks yang diterima. Perubahan ini murni kosmetik di sisi *client* agar format *output* di terminal lebih *readable*.