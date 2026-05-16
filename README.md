## Experiment 2.1: Original Code of Broadcast Chat

**Execution Result:**
![Execution Result](execution_result.png)

**How to run it:**
1. Buka satu terminal dan jalankan server dengan perintah `cargo run --bin server`.
2. Buka beberapa terminal lain (misal 3 terminal) dan jalankan client di masing-masing terminal dengan perintah `cargo run --bin client`.

**What happens when you type some text:**
Ketika kita mengetikkan pesan di salah satu terminal client dan menekan Enter, *client* tersebut akan menangkap input secara asinkron dari standard input (`stdin`) dan mengirimkannya ke *server* melalui WebSocket Stream. 
*Server* yang terus mendengarkan (*listen*) melalui `tokio::select!` akan menerima pesan tersebut dan meneruskannya (mengirimkan) ke *broadcast channel*. Karena semua client yang terhubung telah di-subscribe ke *channel* ini (melalui `bcast_rx`), *server* akan mem-broadcast pesan tersebut kembali ke semua koneksi WebSocket client yang aktif. Akhirnya, pesan tersebut akan tercetak di layar masing-masing terminal client (termasuk terminal milik pengirim itu sendiri).