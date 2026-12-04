# Panduan menambahkan karakter

## Contoh: Asteria

Profil Asteria sudah dibuat di `content/characters/asteria.md`. Gambar profilnya tersimpan lokal di `static/images/characters/asteria.png`, jadi situs tidak bergantung pada tautan gambar luar.

Saat `zola serve` berjalan, buka halaman **Characters** lalu pilih Asteria. Perubahan pada file konten akan dibangun ulang otomatis.

## Menambahkan karakter baru

1. Salin `templates/starter-character.md`.
2. Simpan salinannya di `content/characters/`, misalnya `content/characters/nama-karakter.md`.
3. Isi judul, ringkasan, metadata, dan bagian-bagian Markdown di file tersebut.
4. Letakkan gambar di `static/images/characters/`, lalu isi `portrait` dengan path relatif terhadap folder `static/`, misalnya `images/characters/nama-karakter.png`.
5. Simpan file. Zola akan menampilkan karakter baru di daftar **Characters**.

## Mengisi informasi

Di bagian paling atas file Markdown, antara dua baris `+++`, isi front matter TOML:

```toml
title = "Nama Karakter"
description = "Ringkasan singkat yang tampil di daftar dan halaman profil."
template = "character.html"

[taxonomies]
categories = ["Characters"]
tags = ["Tokoh Utama"]

[extra]
name = "Nama Karakter"
portrait = "images/characters/nama-karakter.png"
aliases = ["Nama panggilan"]
titles = ["Gelar"]
age = "18"
gender = "Perempuan"
birthday = "12 Mei"
height = "165 cm"
species = "Manusia"
occupation = "Penjaga"
affiliation = "Nama organisasi"
status = "Aktif"
first_appearance = "Chapter 1"
quote = "Kutipan karakter"
article_type = "Character"
```

Hapus baris untuk informasi yang belum diketahui atau biarkan nilainya kosong. Kolom kosong tidak ditampilkan di panel profil. Jangan menebak fakta cerita yang belum ditetapkan.

Setelah baris penutup `+++`, tulis isi profil menggunakan Markdown. Judul `#` menjadi bagian halaman, contohnya:

```markdown
# Kepribadian
Tulis informasi kepribadian di sini.

# Penampilan
Tulis ciri-ciri yang sudah ditetapkan.

# Latar belakang
Tulis riwayat karakter.

# Kekuatan dan kemampuan
Tulis kemampuan serta batasannya.

# Hubungan
Tulis hubungan dengan tokoh lain.
```

Bagian yang tidak diperlukan boleh dihapus. Gunakan tautan internal untuk menghubungkan artikel, misalnya `[Organisasi Contoh](/organizations/contoh/)`.

## Lokasi file yang sering dipakai

- Artikel karakter: `content/characters/`
- Gambar karakter: `static/images/characters/`
- Template untuk membuat profil baru: `templates/starter-character.md`
- Tampilan panel informasi karakter: `templates/character.html`
- Daftar karakter dibuat otomatis dari file artikel di folder karakter.

Jalankan `zola serve` untuk pratinjau lokal atau `zola build` untuk memastikan situs berhasil dibangun.
