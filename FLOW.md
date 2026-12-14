# Konsep Alur Game RPG Dungeon Indie

Dokumen ini merangkum kerangka dasar alur permainan (*game flow*) dan siklus bermain (*core gameplay loop*) untuk game RPG bertema penjelajahan dungeon dengan tujuan utama mengalahkan bos besar.

---

## 1. Alur Makro (Progresi Awal Hingga Tamat)

Kerangka 5 babak ini mengatur perjalanan pemain dari menit pertama hingga klimaks permainan:

### Babak 1: Base Camp & Panggilan Petualangan
* **Lokasi:** Desa kecil, pos penjagaan, atau perkemahan tepat di mulut pintu masuk dungeon.
* **Premis Singkat:** Pengenalan ancaman Bos Besar (misalnya: segel kuno yang melemah atau kutukan yang menyebar dari dasar dungeon).
* **Fungsi Gameplay:** Area aman untuk membeli *potion*, menempa/meningkatkan senjata, menyimpan barang, berinteraksi dengan NPC, dan mempelajari kontrol dasar.

### Babak 2: Zona Atas Dungeon (Lantai 1–2)
* **Tingkat Kesulitan:** Rendah (Fase Pengenalan Mekanik).
* **Desain Level:** Koridor relatif sederhana dengan musuh tipe dasar yang pola serangannya mudah dibaca dan dihindari.
* **Tujuan Lantai:** 
  * Mencari kunci gerbang untuk membuka tangga ke lantai berikutnya.
  * Membuka peti *loot* awal.
  * Mempelajari *puzzle* lingkungan sederhana (seperti tuas pembuka pintu atau jebakan duri).

### Babak 3: Penjaga Gerbang & Jalan Pintas (Lantai 3)
* **Tingkat Kesulitan:** Menengah (Titik Uji Kemampuan).
* **Tantangan Utama:** Pemain harus mengalahkan **Mini-Boss** penjaga gerbang sebelum diizinkan turun lebih dalam.
* **Fungsi Gameplay:** Menguji pemahaman pemain terhadap sistem pertarungan dan efektivitas *upgrade* peralatan.
* **Hadiah Penting:** Membuka *shortcut* (lift atau portal sihir) yang terhubung langsung ke Base Camp agar pemain tidak perlu mengulang dari Lantai 1 jika gugur di lantai bawah.

### Babak 4: Zona Dalam & Eskalasi Ancaman (Lantai 4–5)
* **Tingkat Kesulitan:** Tinggi.
* **Atmosfer:** Visual dan musik berubah drastis (misalnya reruntuhan gelap, gua lava, atau labirin beracun) untuk membangun ketegangan menjelang akhir.
* **Variasi Tantangan:** Musuh muncul berkelompok dengan kombinasi serangan jarak dekat (*melee*) dan jarak jauh (*ranged*).
* **Narasi Lingkungan:** Penyisipan catatan kuno, mural dinding, atau NPC yang tersesat untuk membocorkan latar belakang cerita serta petunjuk kelemahan elemen milik Bos Besar.

### Babak 5: Ruang Takhta & Pertarungan Bos Besar (Lantai Terakhir)
* **Persiapan Akhir:** Terdapat satu ruangan aman (*save point* dan pemulihan penuh) tepat sebelum pintu ruangan bos.
* **Pertarungan Bos Besar:**
  * **Fase 1:** Bos menggunakan serangan standar dengan area luas namun memiliki jeda yang bisa diprediksi.
  * **Fase 2 (*Enrage*):** Saat HP bos tersisa di bawah 50%, pola serangannya menjadi lebih cepat, mengubah arena, atau memanggil monster bantuan.
* **Resolusi:** Setelah bos kalah, tampilkan adegan penutup (*ending*), daftar kredit, dan opsi kembali ke Base Camp (*post-game*) untuk menyelesaikan misi sampingan yang tersisa.

---

## 2. Core Gameplay Loop (Siklus Bermain)

Untuk menjaga ritme permainan tetap menarik di setiap lantai, pastikan aktivitas pemain berputar pada 4 langkah utama berikut:

1. **Eksplorasi:** Menjelajahi ruangan gelap, membuka peta, menghindari jebakan, dan memecahkan *puzzle* kecil.
2. **Pertarungan:** Melawan monster sambil mengelola sumber daya (HP, MP/stamina, dan *item* penyembuh).
3. **Loot & Hadiah:** Mengumpulkan koin, material *crafting*, atau perlengkapan baru dari musuh dan peti tersembunyi.
4. **Upgrade:** Kembali ke Base Camp (melalui *shortcut* atau *item* teleportasi) untuk memperkuat karakter dan perlengkapan sebelum turun ke lantai yang lebih dalam.

---

## 3. Opsi Skala Produksi Indie

Pilih salah satu pendekatan struktur level berikut sesuai dengan kapasitas waktu dan ukuran tim pengembangan:

| Pendekatan | Cara Kerja Alur | Kelebihan untuk Developer Indie |
| :--- | :--- | :--- |
| **Linear / Handcrafted** *(Contoh: Undertale, Zelda 2D)* | Peta dungeon didesain secara manual. Cerita mengalir lurus dari lantai ke lantai hingga bos besar dikalahkan. | Lebih mudah mengontrol kurva kesulitan, penempatan *puzzle*, dan penyampaian alur cerita. |
| **Roguelite** *(Contoh: Hades, Moonlighter)* | Susunan ruangan diacak setiap kali masuk. Jika karakter mati, pemain kembali ke Base Camp namun tetap menyimpan *upgrade* permanen. | Durasi main (*replayability*) tinggi meskipun jumlah aset dan lantai tidak terlalu banyak. |

> **Rekomendasi Solo Developer:** Format **Linear dengan 3–5 lantai padat** atau **Roguelite berdurasi singkat** adalah titik awal paling realistis agar proyek dapat diselesaikan tepat waktu tanpa *scope creep*.