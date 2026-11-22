fn main() {
    use pandadown::panir::*;
    println!(
        "Inline {} Block {} String {} Attr {} Target {}",
        std::mem::size_of::<Inline>(),
        std::mem::size_of::<Block>(),
        std::mem::size_of::<String>(),
        std::mem::size_of::<Attr>(),
        std::mem::size_of::<Target>()
    );
    let path = std::env::args().nth(1).unwrap();
    let input = std::fs::read_to_string(path).unwrap();
    let t = std::time::Instant::now();
    let doc = pandadown::parse_format(&input, "commonmark").unwrap();
    println!("parse {:?}", t.elapsed());
    let mut n = 0usize;
    let mut strs = 0usize;
    fn count_i(xs: &[Inline], n: &mut usize, s: &mut usize) {
        for x in xs {
            *n += 1;
            if let Inline::Str(t) = x {
                *s += t.len();
            }
            match x {
                Inline::Emph(c) | Inline::Strong(c) => count_i(c, n, s),
                Inline::Link(l) => count_i(&l.content, n, s),
                _ => {}
            }
        }
    }
    fn count_b(bs: &[Block], n: &mut usize, s: &mut usize) {
        for b in bs {
            match b {
                Block::Para(x) | Block::Plain(x) => count_i(x, n, s),
                Block::Header(h) => count_i(&h.content, n, s),
                Block::BulletList(items) => items.iter().for_each(|i| count_b(i, n, s)),
                Block::OrderedList(l) => l.content.iter().for_each(|i| count_b(i, n, s)),
                Block::BlockQuote(x) => count_b(x, n, s),
                _ => {}
            }
        }
    }
    count_b(&doc.blocks, &mut n, &mut strs);
    println!(
        "inlines {n} str bytes {strs} => ~{} MB of Inline structs",
        (n * std::mem::size_of::<Inline>()) >> 20
    );
    let t = std::time::Instant::now();
    let html = pandadown::to_html(&doc);
    println!("html {:?} {} bytes", t.elapsed(), html.len());
}
