//! Try a reader on a file: cargo run --example dump -- <file.epub> [out.json]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t = std::time::Instant::now();
    let book = reader_lib::parse_book(&args[1]).expect("parse");
    eprintln!(
        "{} — {} | {} chapters | {:?}",
        book.title,
        book.author,
        book.chapters.len(),
        t.elapsed()
    );
    for (i, c) in book.chapters.iter().take(12).enumerate() {
        let words: usize = c
            .blocks
            .iter()
            .map(|b| {
                b.s.iter()
                    .map(|s| s.t.split_whitespace().count())
                    .sum::<usize>()
            })
            .sum();
        eprintln!(
            "  {i:>3}. {} ({} blocks, {} words)",
            c.title,
            c.blocks.len(),
            words
        );
    }
    if let Some(out) = args.get(2) {
        std::fs::write(out, serde_json::to_vec(&book).unwrap()).unwrap();
    }
}
