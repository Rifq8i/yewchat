# komunikasi via websocket
![alt text](image.png)
YewChat adalah aplikasi berbasis WebAssembly yang di-compile dari Rust menggunakan Yew framework. Saat user login, client membuka koneksi WebSocket ke server (port 8080) dan mengirim pesan register dengan username. Server menyimpan daftar user yang terhubung. Ketika user mengirim pesan, pesan tersebut dikirim via WebSocket ke server, lalu server broadcast ke semua client yang terhubung dalam format JSON {"message_type": "Message", "message_content": "..."}. Seperti pada gambar, disini Rifqi mengirim pesan, lalu pesan dapat diterima oleh chaeyoung, berlaku pula sebaliknya.

