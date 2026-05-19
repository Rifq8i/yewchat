# komunikasi via websocket
![alt text](image.png)
YewChat adalah aplikasi berbasis WebAssembly yang di-compile dari Rust menggunakan Yew framework. Saat user login, client membuka koneksi WebSocket ke server (port 8080) dan mengirim pesan register dengan username. Server menyimpan daftar user yang terhubung. Ketika user mengirim pesan, pesan tersebut dikirim via WebSocket ke server, lalu server broadcast ke semua client yang terhubung dalam format JSON {"message_type": "Message", "message_content": "..."}. Seperti pada gambar, disini Rifqi mengirim pesan, lalu pesan dapat diterima oleh chaeyoung, berlaku pula sebaliknya.

# eksperimen
![alt text](image-1.png)
Pada experiment ini, saya menambahkan beberapa perubahan kreatif pada tampilan YewChat agar lebih modern dan menarik. pada index.html, saya Menambahkan CSS global dengan tema gelap (dark theme), dimana background jadi navy gelap, font ke Segoe UI, dan reset margin dan padding. Di login.rs, saya mengubah sedikit tampilan sehingga a IndonesiaInput field dengan styling modern, background biru gelap, border berwarna merah Tombol "Masuk ke Chat 🚀" dengan disabled state (tidak bisa diklik jika username kurang dari 2 karakter).Halaman ter-center secara vertikal dan horizontal menggunakan flexbox dengan min-height:100vh dan width:100%

