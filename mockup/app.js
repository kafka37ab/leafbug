// Data contoh untuk mockup
const books = [
  { title: "Judul Buku 1", author: "Penulis A" },
  { title: "Judul Buku 2", author: "Penulis B" },
  { title: "Judul Buku 3", author: "Penulis C" },
];

document.getElementById("grid").innerHTML = books
  .map((b) => `<a class="book" href="reader.html"><div class="cover"></div><b>${b.title}</b><br>${b.author}</a>`)
  .join("");
