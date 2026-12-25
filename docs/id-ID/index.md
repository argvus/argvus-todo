---
title: ARGVUS TODO
description: Pengelola tugas lokal untuk desktop Linux, di jendela atau di terminal.
---

# ARGVUS TODO

ARGVUS TODO menyimpan proyek, bagian, dan tugas Anda di komputer Anda. Aplikasi ini memiliki jendela (GTK 4) dan antarmuka terminal (Ratatui), dan keduanya menampilkan data yang sama. Tidak ada data yang dikirim ke server.

ARGVUS TODO adalah proyek mandiri. Aplikasi ini berjalan tanpa desktop ARGVUS. Jika paket `argvus` terpasang, `argvus todo` juga akan menjalankannya.

```bash
argvus-todo                 # jendela, atau antarmuka terminal saat tidak ada layar yang tersedia
argvus-todo --gui           # jendela
argvus-todo --tui           # antarmuka terminal
argvus-todo quick-add       # lapisan kecil untuk menambahkan satu tugas
```

## Organisasi

Pekerjaan Anda diatur dalam tiga tingkat:

- **Proyek**: kelompok terbesar, misalnya "Rumah" atau "Situs web".
- **Bagian**: daftar di dalam proyek, misalnya "Berikutnya" atau "Menunggu".
- **Tugas**: item dengan judul (hingga 500 karakter) dan deskripsi opsional (hingga 10000 karakter, baris baru diizinkan).

Nama proyek dan bagian dapat berisi hingga 120 karakter. Judul dan nama dipangkas spasi di awal dan akhirnya, tidak boleh kosong, dan tidak boleh berisi karakter kontrol. Deskripsi juga dipangkas, dan deskripsi kosong akan dihapus.

## Menyelesaikan dan menghapus

**Menyelesaikan** tugas dapat dibatalkan. Tugas yang selesai pindah ke area **Selesai (n)** di akhir bagiannya. Tugas itu mempertahankan posisi aslinya, sehingga saat dipulihkan ia kembali ke tempatnya. Tekan **Spasi** (atau gunakan menu tugas) untuk menyelesaikan atau memulihkan tugas. Area Selesai dapat dibuka atau dilipat. Pengaturan menentukan apakah area itu terbuka saat awal.

**Menghapus** bersifat permanen dan terpisah dari menyelesaikan. ARGVUS TODO selalu meminta konfirmasi terlebih dahulu dan menempatkan fokus pada **Batal**. Menghapus proyek juga menghapus bagian dan tugasnya. Menghapus bagian juga menghapus tugasnya. Konfirmasi menampilkan jumlah bagian dan tugas yang akan dihapus.

## Cari

Tekan **/** di jendela atau di antarmuka terminal untuk pergi ke bilah pencarian di atas bagian. Bilah ini menyaring bagian dan tugas proyek yang terbuka saat Anda mengetik; proyek lain tidak dicari.

- Huruf besar-kecil dan aksen tidak berpengaruh: `secao` menemukan “Seção”. Sebagian kata sudah cukup. Dengan beberapa kata, semuanya harus ditemukan, dalam urutan apa pun, masing-masing di nama bagian, judul tugas, atau deskripsi tugas.
- Bagian yang ditemukan lewat namanya menampilkan semua tugasnya. Selain itu, hanya tugas yang cocok yang tampil di bawah bagiannya. Tugas yang sudah selesai dan tugas di bagian yang diciutkan juga ditemukan; status ciut yang tersimpan tidak berubah. Jumlah dan kemajuan tetap menampilkan total proyek.
- **Enter** atau **Bawah** pergi ke hasil, dan **Esc** menghapus pencarian. Menekan **/** lagi memilih teksnya, sehingga ketikan berikutnya menggantinya.
- Selama pencarian, menyelesaikan, mengedit, dan menghapus berjalan seperti biasa; menciutkan bagian dan memindahkan item dinonaktifkan. Membuat proyek, bagian, atau tugas mengakhiri pencarian. Mengganti proyek mempertahankan teks dan mencari di proyek baru.
- Bilah pencarian tidak ditampilkan jika proyek tidak punya bagian.

## Jendela

Jendela dibuka dengan ukuran `1380 × 840`, sama dengan ukuran ARGVUS Control Center; di ARGVUS jendela ini melayang, terpusat di layar. Jendela memiliki bilah sisi dengan daftar **Proyek** yang menampilkan jumlah tugas yang belum selesai di setiap proyek, serta entri **Proyek baru** (p), **Cadangan dan ekspor** (b), dan **Pengaturan** (,). Papan di sebelah kanan dimulai dengan nama dan ringkasan (tugas belum selesai, selesai, dan total) dari proyek yang dipilih. Setiap bagian menampilkan namanya beserta jumlah tugas belum selesai dan selesai. **+** pada header bagian menambahkan tugas ke bagian tersebut (**n** melakukan hal yang sama di bagian saat ini). Ikon pensil di sebelah **+** mengganti nama bagian (sama seperti **e** atau **F2**). Papan juga menampilkan area Selesai dan **Tambah bagian**.

Klik di mana saja pada header bagian, atau tekan Enter pada header yang dipilih, untuk menciutkan atau memperluas bagian. Panah di awal header hanya menunjukkan status: menghadap ke bawah saat bagian diperluas dan ke samping saat diciutkan, dan berputar sebentar ketika status berubah. Menu aksi bagian tetap menawarkan **Ciutkan bagian** atau **Perluas bagian**. Bagian yang diciutkan hanya menampilkan header-nya; tugasnya, baris **Tambah tugas**, dan area Selesainya disembunyikan. Tombol **Ciutkan semua** atau **Perluas semua** di header proyek melakukan hal yang sama untuk semua bagian proyek (Shift+C): jika ada bagian yang diperluas, semuanya diciutkan; jika semuanya diciutkan, semuanya diperluas. Status ini disimpan di basis data, sehingga antarmuka terminal dan jendela menampilkan status yang sama.

Pintasan keyboard di jendela, ketika tidak ada kolom teks yang memiliki fokus:

| Tombol | Aksi |
|---|---|
| Kiri / Kanan | Berpindah antara bilah sisi dan papan |
| Atas / Bawah | Memindahkan pilihan |
| / | Pergi ke bilah pencarian |
| Spasi | Menyelesaikan atau memulihkan tugas yang dipilih |
| n | Tugas baru (di papan) atau proyek baru (di bilah sisi) |
| s | Bagian baru |
| p | Proyek baru |
| e, E, atau F2 | Mengedit item yang dipilih |
| d atau Delete | Menghapus item yang dipilih (setelah konfirmasi) |
| Alt + Atas / Bawah | Memindahkan item yang dipilih ke atas atau ke bawah |
| b | Cadangan dan ekspor |
| Koma | Pengaturan |
| c | Menciutkan atau memperluas bagian dari baris yang dipilih |
| Shift + C | Menciutkan atau memperluas semua bagian proyek (tombol Shift yang menentukan, bukan Caps Lock) |
| Esc | Hapus pencarian aktif dulu; jika tidak, kembali, atau menutup jendela dari bilah sisi |

Di editor, Tab berpindah ke kolom berikutnya, **Ctrl+S** atau **Ctrl+Enter** menyimpan, dan Esc membatalkan. **Ctrl+P** berpindah antara tab **Tulis** dan **Pratinjau** pada deskripsi tugas. Di halaman cadangan, **c** membuat cadangan dan **x** mengekspor JSON.

ARGVUS TODO memeriksa basis data setiap detik. Ketika sebuah tugas berubah di antarmuka terminal atau di baris perintah, jendela diperbarui sendiri.

Di bawah judul setiap tugas, papan menampilkan deskripsi yang diformat sebagai Markdown, hingga empat baris; teks lengkapnya ada di tooltip. Deskripsi memiliki dua tab, **Tulis** dan **Pratinjau**, di samping label Deskripsi; keduanya ditampilkan satu per satu dengan lebar penuh. Editor terbuka di **Tulis**, yang berisi kolom teks dengan satu baris yang mendaftar sintaks Markdown di bawahnya. **Pratinjau** menampilkan teks yang sudah diformat. Yang didukung: judul, **tebal**, *miring*, ~~coret~~, `kode sebaris`, blok kode, daftar berpoin, bernomor, dan bertingkat, daftar tugas `[x]`, kutipan, garis horizontal, dan tautan. Hanya tautan `http`, `https`, dan `mailto` yang bisa diklik; HTML mentah ditampilkan sebagai teks. Deskripsi disimpan persis seperti yang Anda ketik.

Tombol mati dan tombol Compose membuat huruf beraksen di kolom teks jendela dan di overlay tambah cepat (misalnya ´ diikuti a menghasilkan á), tanpa perlu metode input. Antarmuka terminal juga menerimanya, termasuk saat dibuka dari peluncur (memerlukan paket `argvus` yang diperbarui).

## Tambah cepat

`argvus-todo quick-add` membuka lapisan kecil untuk menambahkan satu tugas. Ketik judulnya, pilih bagian dari daftar yang dapat disaring (ditampilkan sebagai "Proyek › Bagian"), lalu tekan Enter. Lapisan ini tertutup setelah menambahkan. Atas dan Bawah memilih bagian, Tab berpindah ke kolom berikutnya, dan Esc menutup lapisan. Entri desktop juga memiliki aksi **Tambah cepat**. Pada kompositor Wayland yang mendukung layer-shell, lapisan ini tampil sebagai overlay; jika tidak, ia menjadi jendela biasa yang kecil.

## Antarmuka terminal

Jalankan dengan `argvus-todo --tui`. Ukuran minimum adalah 60 kolom × 18 baris.

Bagian menampilkan ▾ saat diperluas dan ▸ saat diciutkan. `c` menciutkan atau memperluas bagian dari baris yang dipilih, `Shift+C` untuk semua bagian proyek; Enter pada header bagian juga menciutkan atau memperluas bagian tersebut. Bagian yang diciutkan hanya menampilkan header-nya. `e` atau F2 pada header bagian mengganti namanya. Papan menampilkan jumlah tugas yang belum selesai dan yang sudah selesai di setiap bagian, dan di bawah judul setiap tugas baris pertama deskripsinya, tanpa tanda Markdown. Di luar editor tugas, antarmuka terminal tidak pernah menangkap mouse: di setiap halaman lain terminal tetap memegang penunjuk, pilihan, salinan, dan tempel dengan tombol kanan, serta antarmuka tidak memiliki kontrol mouse.

`v` pada tugas membuka deskripsi terformat-nya dalam popup hanya-baca; tugas tanpa deskripsi menampilkan pesan "Tugas ini tidak memiliki deskripsi.". Di dalam popup, ↑↓ / j k, PgUp / PgDn, dan Home / End menggulir isinya, Enter membuka editor tugas, dan Esc, q, atau v menutupnya.

Enter pada tugas membuka editor tugas, halaman dengan kolom Judul dan kolom Deskripsi. Deskripsi memiliki dua tab, **Tulis** (teks) dan **Pratinjau** (Markdown terformat), dan baris sintaks Markdown ditampilkan di bawahnya. `n` di papan dan baris tambah tugas membuka halaman yang sama dalam keadaan kosong. Tab berpindah antara judul dan deskripsi, Ctrl+P beralih antara Tulis dan Pratinjau, dan di Pratinjau ↑↓ / j k, PgUp / PgDn, serta Home / End menggulir. Ctrl+S menyimpan, Enter di kolom judul juga menyimpan, dan Esc membatalkan. Judul wajib diisi: menyimpan tanpa judul menampilkan kesalahan dan halaman tetap terbuka.

Editor tugas memenuhi seluruh lebar dan kolomnya tidak memiliki bingkai samping, sehingga pemilihan terminal dengan Shift hanya menyalin teks, tanpa bingkai, margin, atau spasi di akhir baris. Paragraf panjang yang terpotong menjadi beberapa baris di layar disalin dengan pemisah baris di akhir setiap baris pada pemilihan itu, sedangkan pemilihan mouse di dalam antarmuka tidak menambah pemisah; untuk menyalin persis, pilih dengan Shift dan tombol panah (atau Ctrl+A), lalu tekan Ctrl+C. Di kolom deskripsi (tab **Tulis**), ↑ dan ↓ berpindah antarbaris seperti tampilannya di layar, termasuk baris dari paragraf panjang yang terpotong sesuai lebar kotak, dan mempertahankan kolom; di baris pertama ↑ pergi ke awal teks, dan di baris terakhir ↓ pergi ke akhir teks. Home dan End pergi ke awal dan akhir baris, **Ctrl+Home** dan **Ctrl+End** ke awal dan akhir teks. Shift dengan tombol panah, Home, atau End memilih teks di judul dan deskripsi, dan **Ctrl+A** memilih seluruh kolom. Mengetik atau menempel menggantikan pilihan, dan Backspace atau Delete menghapusnya. **Ctrl+Z** membatalkan perubahan terakhir di judul atau deskripsi, satu kata atau satu rangkaian penghapusan sekali waktu (hingga 100 langkah per kolom), dan **Ctrl+Y** mengulanginya. **Ctrl+C** menyalin pilihan, atau seluruh kolom jika tidak ada yang dipilih (di Pratinjau, pilihan tanpa tanda Markdown, dan tanpa pilihan deskripsi seperti yang ditulis, dengan Markdown-nya), dan baris status menampilkan "Disalin ke papan klip". **Ctrl+V** menempelkan papan klip ke judul, deskripsi, dan dialog ganti nama; di Wayland dibaca dengan `wl-paste` (paket `wl-clipboard`); jika tidak dapat dibaca, baris status meminta menempel dengan **Ctrl+Shift+V**, yaitu tempel bawaan terminal. Di Wayland penyalinan memakai `wl-copy` (paket yang sama); jika tidak, memakai urutan escape papan klip terminal (OSC 52). Di terminal ARGVUS (kitty), teks yang dipilih terminal dengan mouse disalin otomatis, dan **Ctrl+Shift+C** juga menyalin.

Di editor tugas, seret dengan tombol kiri mouse hanya memilih teks di dalam judul atau deskripsi (Tulis atau Pratinjau), tidak pada bagian halaman lainnya; kedua karakter di ujung ikut terpilih. Klik saja hanya menempatkan keyboard dan kursor di situ, tanpa menyalin apa pun. Saat tombol dilepas, pilihan disalin sekali dan baris status menampilkan "Disalin ke papan klip". Jika saat menyeret penunjuk berada di baris pertama atau terakhir deskripsi, atau di luar kotak, teks bergulir baris demi baris dan pilihan melebar sampai awal atau akhir teks. Roda mouse menggulir deskripsi tiga baris; saat menyeret, roda juga memperluas pilihan. Kursor tetap di tempatnya, dan tombol berikutnya membawa tampilan kembali ke kursor. Di Tulis dan judul, pilihan dengan mouse sama dengan Shift dengan tombol panah: mengetik menggantikannya, Backspace/Delete menghapusnya, Ctrl+C menyalinnya. Di Pratinjau, pilihan disalin seperti yang ditampilkan: teks berformat, satu baris per baris layar, tanpa tanda Markdown. Tombol kanan menempelkan papan klip ke kolom yang sedang dipakai, sama seperti Ctrl+V. Dengan menahan Shift, mouse dikembalikan ke terminal: pilihan terminal sendiri memilih baris layar utuh, klik ganda memilih satu kata, dan tombol tengah berfungsi seperti di terminal. Pilihan itu tetap hanya menyalin teks, karena kolom tidak memiliki bingkai samping; paragraf yang terbungkus lalu mendapat pemisah baris di setiap baris layar.

| Tombol | Aksi |
|---|---|
| Atas / Bawah, j / k | Memindahkan pilihan |
| / | Pergi ke bilah pencarian |
| Home / End | Pergi ke baris pertama atau terakhir |
| Tab, Kiri / Kanan | Berpindah antara daftar proyek dan papan |
| Enter | Membuka proyek; pada header bagian, menciutkan atau memperluas; pada tugas, membuka editor tugas |
| Spasi | Menyelesaikan atau memulihkan tugas yang dipilih |
| n | Tugas baru (di papan) atau proyek baru (di daftar proyek) |
| s | Bagian baru |
| p | Proyek baru |
| e atau F2 | Mengganti nama proyek atau bagian |
| v | Melihat deskripsi terformat (popup: ↑↓ / j k gulir, PgUp / PgDn, Home / End; Enter mengedit, Esc, q, atau v menutup) |
| c | Menciutkan atau memperluas bagian dari baris yang dipilih |
| Shift+C | Menciutkan atau memperluas semua bagian proyek |
| d atau Delete | Menghapus item yang dipilih (setelah konfirmasi) |
| K / J atau Alt + Atas / Bawah | Memindahkan item yang dipilih ke atas atau ke bawah |
| b | Cadangan (c membuat cadangan, x mengekspor JSON) |
| Koma | Pengaturan |
| ? | Bantuan |
| Esc | Hapus pencarian aktif dulu; jika tidak, kembali, atau keluar dari daftar proyek |
| q | Keluar (Ctrl+C juga keluar) |

Caps Lock tidak mengubah tombol-tombol ini di terminal yang mendukung protokol keyboard kitty (kitty mendukungnya); antarmuka mengaktifkan protokol ini selama tidak ada kolom teks yang memegang keyboard. Di terminal lain, Caps Lock mengirim huruf kapital yang berfungsi seperti Shift: dengan Caps Lock aktif, `c` berfungsi sebagai `Shift+C`.

## Memilih antarmuka

`argvus-todo` tanpa flag memilih antarmuka dalam urutan ini:

1. Flag `--gui` atau `--tui`.
2. Jika ARGVUS terpasang, yang berlaku pilihan di Pusat Kendali ARGVUS (lihat di bawah).
3. Tanpa ARGVUS, pengaturan `interface` di `config.toml`.
4. Jendela, jika layar tersedia (`WAYLAND_DISPLAY` atau `DISPLAY`); jika tidak, antarmuka terminal.

Jika ARGVUS terpasang, yang berlaku adalah pilihan di Pusat Kendali ARGVUS: Penampilan → Gaya Aplikasi → Antarmuka aplikasi → ARGVUS TODO (atau `argvus control-center appearance todo`). Pengaturan **Antarmuka yang dibuka secara default** mengubah nilai yang sama dan menampilkan «Dibagikan dengan Pusat Kendali ARGVUS». Jika ARGVUS menolak nilai tersebut, aplikasi menampilkan galat dan mempertahankan pilihan sebelumnya.

Ketika antarmuka terminal dimulai di luar terminal, misalnya dari menu aplikasi, ARGVUS TODO membuka jendela terminal untuknya melalui `argvus tui-terminal`. Ini memerlukan paket `argvus`.

## Hanya satu instans

Setiap jendela dan antarmuka terminal hanya dibuka dalam satu salinan. Membukanya lagi akan memunculkan yang sudah terbuka, bukan membuka salinan kedua.

- `argvus-todo --gui` memunculkan jendela yang terbuka; di bawah Hyprland, aplikasi juga berpindah ke ruang kerja jendela itu.
- `argvus-todo --tui` di dalam terminal berjalan di terminal itu dan tidak diperiksa. Jika dimulai di luar terminal (misalnya dari menu aplikasi), jendela terminal yang sudah terbuka akan dimunculkan jika ada; ini hanya berfungsi di bawah Hyprland.
- Di luar Hyprland, saat antarmuka terminal dimulai, tidak ada pemeriksaan terhadap jendela yang terbuka. Berkas kunci `argvus-todo-tui.lock` di `$XDG_RUNTIME_DIR` hanya mencegah dua kali mulai pada saat yang sama.
- Tanpa flag, saat jendela dipilih, `argvus-todo` berperilaku seperti `--gui`: membawa jendela yang terbuka ke depan dan, di bawah Hyprland, berpindah ke workspace-nya.
- Tambah cepat (`argvus-todo quick-add`) terpisah dan tidak terpengaruh.

## Pengaturan

Buka Pengaturan dengan tombol koma atau dari bilah sisi. Pengaturan disimpan ke `config.toml` hanya ketika Anda menyimpannya:

- **Antarmuka**: `gui` atau `tui`, dipakai ketika tidak ada flag yang diberikan.
- **Tampilkan yang selesai**: apakah area Selesai terbuka saat awal.

Halaman pengaturan juga menampilkan folder data, dengan tombol untuk membukanya.

## Lokasi data Anda

Semua data disimpan dalam satu folder:

```text
~/.config/argvus/todo/        (atau $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               pengaturan, hanya ditulis ketika Anda menyimpannya
├── data/argvus-todo.db       proyek, bagian, dan tugas Anda
├── backups/sqlite/           cadangan SQLite
├── backups/json/             ekspor JSON yang dibuat secara bawaan
└── exports/                  folder yang disarankan untuk ekspor
```

Folder hanya dapat dibaca oleh Anda, dan berkas bersifat pribadi bagi pengguna Anda. Data tidak menyimpan path mesin Anda, sehingga folder dapat disalin apa adanya.

## Cadangan

Cadangan dibuat di jendela (**Cadangan dan ekspor**, lalu **Buat cadangan**), di antarmuka terminal (**b**, lalu **c**), atau dari baris perintah:

```bash
argvus-todo backup                 # buat cadangan sekarang
argvus-todo backups                # daftar cadangan, terbaru lebih dulu
argvus-todo backups --json         # daftar yang sama dalam JSON
argvus-todo verify FILE            # periksa cadangan dan hitung isinya
```

Cadangan adalah berkas SQLite lengkap, dengan nama seperti `argvus-todo-2026-12-15_22-30-00.db`. Cadangan tetap konsisten meskipun aplikasi sedang digunakan. Cadangan tidak pernah dihapus otomatis: hapus sendiri berkas lama ketika Anda tidak membutuhkannya lagi.

### Memulihkan

```bash
argvus-todo restore FILE
```

Pemulihan memeriksa berkas terlebih dahulu. Lalu data saat ini disimpan sebagai cadangan pengaman bernama `argvus-todo-before-restore-….db` di `backups/sqlite/`, cadangan lama diperbarui ke format saat ini, dan data diganti. Jendela dan antarmuka terminal yang terbuka menampilkan data yang dipulihkan. Tanpa `--yes`, perintah meminta konfirmasi di terminal dan tidak berjalan tanpa terminal.

Pemulihan yang sama tersedia di antarmuka. Di jendela, buka **Cadangan dan ekspor** (`b`): daftar menampilkan setiap cadangan, dan memilih salah satunya meminta konfirmasi sebelum dipulihkan. **Pulihkan dari berkas…** membuka dialog berkas. Di antarmuka terminal, tekan `b`, pilih cadangan dengan Enter, atau pilih **Pulihkan dari berkas…** untuk mengetik path. Pada konfirmasi, fokus pertama ada pada **Batal**.

## Ekspor dan impor JSON

Ekspor menulis semua proyek, bagian, dan tugas, beserta urutan, status selesai, dan tanggalnya, ke berkas JSON yang dapat dibaca tanpa ARGVUS TODO:

```bash
argvus-todo export-json                 # ke backups/json/
argvus-todo export-json ~/todo.json     # ke path pilihan Anda
```

Anda juga dapat memilih **Ekspor JSON** di halaman cadangan jendela (x di antarmuka terminal).

```bash
argvus-todo import-json FILE            # meminta konfirmasi
argvus-todo import-json FILE --yes      # mengimpor tanpa bertanya
```

Impor **mengganti semua data** dengan isi berkas. Berkas diperiksa lengkap terlebih dahulu; jika tidak valid, tidak ada yang berubah. Setiap bagian memiliki kolom `"collapsed"` (`true` atau `false`). Versi format tetap 1: berkas tanpa kolom ini diimpor dengan semua bagian diperluas, dan rilis lama mengabaikan kolom ini. Jika valid, data saat ini disimpan lebih dulu sebagai cadangan pengaman bernama `argvus-todo-before-import-….db` di `backups/sqlite/`.

Jendela dan antarmuka terminal juga dapat mengekspor dan mengimpor. Di halaman **Cadangan dan ekspor**, **Ekspor JSON** menyimpan berkas ke folder bawaan, **Ekspor JSON ke…** meminta tujuan (dialog berkas di jendela, path di antarmuka terminal), dan **Impor JSON…** mengganti semua data dengan berkas yang dipilih setelah konfirmasi. Fokus pertama ada pada **Batal**.

## Pindah ke komputer lain

Salin folder `~/.config/argvus/todo/` ke lokasi yang sama di komputer lain, atau salin hanya `backups/json/` atau berkas ekspor lalu gunakan `import-json` di sana. Salinan ini berfungsi di instalasi Linux lain, dan repositori dotfiles dapat membawanya bersama pengaturan Anda yang lain.

## Basis data rusak

Jika `data/argvus-todo.db` rusak, atau bukan basis data ARGVUS TODO, antarmuka menampilkan petunjuk. Untuk memulihkan, jalankan:

```bash
argvus-todo restore FILE
```

Berkas yang rusak tidak dihapus. Berkas itu diganti namanya menjadi `argvus-todo.db.damaged.<time>` di sebelah basis data, dan cadangan dipulihkan ke basis data baru.

## Referensi baris perintah

| Perintah | Tujuan |
|---|---|
| `argvus-todo` | Membuka antarmuka yang dipilih lewat flag atau pengaturan |
| `argvus-todo --gui`, `--tui` | Membuka jendela atau antarmuka terminal |
| `argvus-todo quick-add` | Membuka lapisan tambah cepat |
| `argvus-todo backup` | Membuat cadangan SQLite |
| `argvus-todo backups [--json]` | Menampilkan daftar cadangan |
| `argvus-todo verify FILE` | Memeriksa cadangan SQLite |
| `argvus-todo restore FILE [--yes]` | Mengganti data dengan cadangan |
| `argvus-todo export-json [PATH]` | Mengekspor ke JSON |
| `argvus-todo import-json FILE [--yes]` | Mengganti data dengan ekspor JSON |
| `argvus-todo --help`, `--version` | Bantuan dan versi |

`argvus todo` menjalankan perintah yang sama ketika paket `argvus` terpasang.
