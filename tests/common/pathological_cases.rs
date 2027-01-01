// Inputs built to be slow: cmark's pathological tests, and more for the
// extensions. Shared by examples/pathological.rs and tests/pathological.rs.

#[allow(clippy::type_complexity)]
pub fn cases() -> Vec<(&'static str, &'static str, Box<dyn Fn(usize) -> String>)> {
    vec![
        ("nested strong emph", "commonmark", Box::new(|n| "*a **a ".repeat(n) + "b" + &" a** a*".repeat(n))),
        ("many emph closers with no openers", "commonmark", Box::new(|n| "a_ ".repeat(n))),
        ("many emph openers with no closers", "commonmark", Box::new(|n| "_a ".repeat(n))),
        ("many link closers with no openers", "commonmark", Box::new(|n| "a]".repeat(n))),
        ("many link openers with no closers", "commonmark", Box::new(|n| "[a".repeat(n))),
        ("mismatched openers and closers", "commonmark", Box::new(|n| "*a_ ".repeat(n))),
        ("openers and closers multiple of 3", "commonmark", Box::new(|n| "a**b".to_owned() + &"c* ".repeat(n))),
        ("link openers and emph closers", "commonmark", Box::new(|n| "[ a_".repeat(n))),
        ("pattern [ (]( repeated", "commonmark", Box::new(|n| "[ (](".repeat(n))),
        ("pattern ![[]() repeated", "commonmark", Box::new(|n| "![[]()".repeat(n))),
        ("nested brackets", "commonmark", Box::new(|n| "[".repeat(n) + "a" + &"]".repeat(n))),
        ("nested block quotes", "commonmark", Box::new(|n| "> ".repeat(n) + "a")),
        ("deeply nested lists", "commonmark", Box::new(|n| (0..n.min(3000)).map(|i| "  ".repeat(i) + "* a\n").collect())),
        ("backticks", "commonmark", Box::new(|n| (1..n.min(3000)).map(|i| "e".to_owned() + &"`".repeat(i)).collect())),
        ("unclosed links A", "commonmark", Box::new(|n| "[a](<b".repeat(n))),
        ("unclosed links B", "commonmark", Box::new(|n| "[a](b".repeat(n))),
        ("unclosed link titles", "commonmark", Box::new(|n| "[a](b \"c".repeat(n))),
        ("unclosed <!--", "commonmark", Box::new(|n| "</".to_owned() + &"<!--".repeat(n))),
        ("unclosed CDATA", "commonmark", Box::new(|n| "<![CDATA[".repeat(n))),
        ("unclosed processing instructions", "commonmark", Box::new(|n| "<?".repeat(n))),
        ("unclosed declarations", "commonmark", Box::new(|n| "<!A".repeat(n))),
        ("unclosed attribute values", "commonmark", Box::new(|n| "<a b=\"".repeat(n))),
        ("many references", "commonmark", Box::new(|n| (0..n).map(|i| format!("[{i}]: u\n")).collect::<String>() + &(0..n).map(|i| format!("[{i}] ")).collect::<String>())),
        ("emphasis in links", "commonmark", Box::new(|n| "[*a".repeat(n) + &"](b)".repeat(n))),
        ("long line", "commonmark", Box::new(|n| "a ".repeat(n * 10))),
        ("many paragraphs", "commonmark", Box::new(|n| "a\n\n".repeat(n))),
        ("smart quotes", "commonmark_x", Box::new(|n| "'a \"b ".repeat(n))),
        ("unclosed math", "commonmark_x", Box::new(|n| "$a ".repeat(n))),
        ("unclosed math braces", "commonmark_x", Box::new(|n| "${a ".repeat(n))),
        ("unclosed display math", "commonmark_x", Box::new(|n| "$$a ".repeat(n))),
        ("tildes and carets", "commonmark_x", Box::new(|n| "~a ^b ".repeat(n))),
        ("attributes", "commonmark_x", Box::new(|n| "a{.b} {#c ".repeat(n))),
        ("unclosed attributes", "commonmark_x", Box::new(|n| "{.a ".repeat(n))),
        ("bracketed spans", "commonmark_x", Box::new(|n| "[a]{.b}[".repeat(n))),
        ("nested brackets with a key", "pfm", Box::new(|n| "[".repeat(n) + "@a" + &"]".repeat(n))),
        ("citation openers", "pfm", Box::new(|n| "[@a ".repeat(n))),
        ("keys before brackets", "pfm", Box::new(|n| "@a [".repeat(n) + &"]".repeat(n))),
        ("citations in brackets", "pfm", Box::new(|n| "[see [@a; @b] ".repeat(n) + &"]".repeat(n))),
        ("keys and semicolons", "pfm", Box::new(|n| "[@a;".repeat(n) + "]")),
        ("nested inline notes", "pfm", Box::new(|n| "^[a ".repeat(n) + &"]".repeat(n))),
        ("unclosed inline notes", "pfm", Box::new(|n| "^[a *b ".repeat(n))),
        ("inline notes with citations", "pfm", Box::new(|n| "^[@a [@b]] ".repeat(n))),
        ("notes in citations' brackets, nested", "pfm", Box::new(|n| "[".to_owned() + &"^[[".repeat(n) + "@a" + &"]]".repeat(n) + " @r]")),
        ("emphasis around native spans before citations", "pfm", Box::new(|n| "*<span>*</span>".repeat(n) + "*@e")),
        ("unclosed TeX groups", "pfm", Box::new(|n| "a \\foo{".repeat(n))),
        ("unclosed TeX options", "pfm", Box::new(|n| "a \\foo[".repeat(n))),
        ("control symbols as arguments, unclosed", "pfm", Box::new(|n| "a \\b\\( \\b\\*{ \\b\\'".repeat(n))),
        ("accents nested as arguments", "pfm", Box::new(|n| format!("a \\b{}{{", "\\'".repeat(n)))),
        ("unclosed environments", "pfm", Box::new(|n| "\\begin{x} ".repeat(n))),
        ("unclosed TeX blocks", "pfm", Box::new(|n| "\\foo{\n".repeat(n))),
        ("unclosed environment blocks", "pfm", Box::new(|n| "\\begin{x}\n".repeat(n))),
        ("TeX options over quoted lines", "pfm", Box::new(|n| "> > > \\foo\n> > > [a]\n".repeat(n / 8) + "> > > [b] c\n")),
        ("TeX blocks in deep quotes", "pfm", Box::new(|n| ("> ".repeat(100) + "\\foo\n").repeat(n / 200))),
        ("example items' later lines", "pfm", Box::new(|n| "(@abcdef) x\n    - y\n".repeat(n / 8))),
        ("escaped spaces", "pfm", Box::new(|n| "a\\ \\\\ ".repeat(n))),
        ("paragraphs and headings ending in backslashes", "pfm", Box::new(|n| "a\\\n\n# b\\\n\n![c](d) \\\n\n".repeat(n / 4))),
        ("a long run of backslashes at a paragraph's end", "pfm", Box::new(|n| "a".to_owned() + &"\\".repeat(n * 2 + 1))),
        ("TeX options with braces that do not close", "pfm", Box::new(|n| "x ".to_owned() + &"\\a[{ ".repeat(n / 5))),
        ("dollars in citation brackets", "pfm", Box::new(|n| "[see @a, ".to_owned() + &"$x ".repeat(n / 3) + "]")),
        ("line blocks and raw TeX in a definition list, apart", "pfm", Box::new(|n| "a\n: b\n\n".to_owned() + &"| x\n\n\\foo\n\n".repeat(n / 12))),
        ("attribute lines that end items", "pfm", Box::new(|n| "- {.x}\n".repeat(n / 7) + "- a")),
        ("display math lines", "pfm", Box::new(|n| "$$\n- a\n".repeat(n))),
        ("unclosed span tags", "pfm", Box::new(|n| "<span>a ".repeat(n))),
        ("span closers", "pfm", Box::new(|n| "[a ".repeat(n) + &"</span>".repeat(n))),
        ("spans and brackets", "pfm", Box::new(|n| "<span>[a ".repeat(n) + &"</span>]".repeat(n))),
        ("nested span tags", "pfm", Box::new(|n| "<span>".repeat(n) + "a" + &"</span>".repeat(n))),
        ("unclosed div tags", "pfm", Box::new(|n| "<div>\n\na\n\n".repeat(n))),
        ("dashed lines", "pfm", Box::new(|n| "---\na\n".repeat(n))),
        ("unclosed abbreviation labels", "pfm+abbreviations", Box::new(|n| "*[a".repeat(n) + "\n")),
        ("abbreviation lines", "pfm+abbreviations", Box::new(|n| "*[a]: b\n".repeat(n) + "*[[c\n")),
        ("headings of escaped brackets", "pfm+mmd_header_identifiers", Box::new(|n| "# a".to_owned() + &"\\]".repeat(n) + "]\n")),
        ("link attribute lines", "pfm+mmd_link_attributes", Box::new(|n| "[r]: /u\n".to_owned() + &"k=v\n".repeat(n) + "k=v x\n")),
        ("spaced references", "pfm+spaced_reference_links", Box::new(|n| "[a] [@b ".repeat(n))),
        ("unclosed braced keys", "pfm", Box::new(|n| "@{a".repeat(n))),
        ("unclosed citation notes in TeX", "pfm", Box::new(|n| "a \\cites(b ".repeat(n))),
        ("TeX citations without groups", "pfm", Box::new(|n| "a \\cites{b}[".repeat(n))),
        ("siunitx arguments", "pfm", Box::new(|n| "\\SIrange{1}[".repeat(n))),
        ("spaced references and braced keys", "pfm+spaced_reference_links", Box::new(|n| "[a] [@{b".repeat(n))),
        ("alike headings", "pfm", Box::new(|n| "# a\n".repeat(n))),
        ("grid lattice", "pfm", Box::new(|n| {
            let k = (n as f64).sqrt() as usize + 1;
            let row = "+".to_owned() + &"-+".repeat(k) + "\n";
            let cell = "|".to_owned() + &" |".repeat(k) + "\n";
            (row.clone() + &cell).repeat(k) + &row
        })),
        ("grid bodies with attributes (grid_tables_x)", "pfm", Box::new(|n| {
            "+---+---+ {.h}\n| a | b |\n".to_owned() + &"+===+===+ {.b}\n| c | d | {.r}\n".repeat(n) + "+---+---+\n"
        })),
        ("grid cell and row attributes (grid_tables_x)", "pfm", Box::new(|n| {
            let row = "| {.x align=left} | {#i .y}   | {.r}\n| c               | d         |\n+-----------------+-----------+\n";
            "+-----------------+-----------+\n| a               | b         |\n+=================+===========+\n".to_owned() + &row.repeat(n / 3)
        })),
        ("grid attributes unclosed (grid_tables_x)", "pfm", Box::new(|n| {
            "+---+---+\n".to_owned() + &"| a | b | {k=\"x\n".repeat(n) + "+---+---+\n"
        })),
        ("captions of several blocks (table_captions_x)", "pfm", Box::new(|n| {
            "| a |\n|---|\n| b |\n\n: c {short-caption=\"d\"}\n\n  e\n\n  - f\n\n".repeat(n)
        })),
        ("grid without corners", "pfm", Box::new(|n| "+-+-+\n| + |\n".repeat(n))),
        ("captions before tables, after paragraphs (pfm)", "pfm", Box::new(|n| "a\n\n: b\n\n| c |\n|---|\n\n".repeat(n / 24))),
        ("grid cells traced inside a spanning one", "pfm", Box::new(|n| "+---+---+\n+===+===+\n".to_owned() + &"| a +---+\n".repeat(n / 10) + "+-------+\n")),
        ("backslash math openers", "pfm+tex_math_single_backslash+tex_math_double_backslash", Box::new(|n| "\\( \\[ \\\\( a ".repeat(n))),
        ("backslash math, comments without a newline", "pfm+tex_math_single_backslash", Box::new(|n| "\\( a %".repeat(n) + "\\)")),
        ("backslash math, unclosed groups", "pfm+tex_math_single_backslash", Box::new(|n| "\\( {a ".repeat(n) + "\\)")),
        ("unclosed quoted span attributes (pfm)", "pfm", Box::new(|n| "[a]{k=\"b \\\" ".repeat(n))),
        ("unclosed quoted heading attributes (pfm)", "pfm", Box::new(|n| "# a {k='b {k=\"c\n".repeat(n))),
        ("reference definitions before block starts (pfm)", "pfm", Box::new(|n| (0..n).map(|i| format!("[{i}]: u\n#x\n- \n")).collect::<String>())),
        ("mark openers", "pfm+mark", Box::new(|n| "==a ".repeat(n))),
        ("simple table headers", "pfm", Box::new(|n| "a  b\n-- --\n".repeat(n))),
        ("multiline table starts", "pfm", Box::new(|n| "-- --\na  b\n\n".repeat(n))),
        ("nested spans", "commonmark_x", Box::new(|n| "[".repeat(n) + "a" + &"]{.b}".repeat(n))),
        ("footnote refs", "commonmark_x", Box::new(|n| "[^a]".repeat(n) + "\n\n[^a]: b\n")),
        ("many footnotes", "commonmark_x", Box::new(|n| (0..n).map(|i| format!("[^{i}]")).collect::<String>() + "\n\n" + &(0..n).map(|i| format!("[^{i}]: x\n\n")).collect::<String>())),
        ("nested fenced divs", "commonmark_x", Box::new(|n| (0..n.min(3000)).map(|i| ":".repeat(3 + i) + " a\n").collect::<String>() + "x\n")),
        ("wide pipe table", "commonmark_x", Box::new(|n| "|a".repeat(n) + "|\n" + &"|-".repeat(n) + "|\n" + &"|b".repeat(n) + "|\n")),
        ("long pipe table", "commonmark_x", Box::new(|n| "|a|b|\n|-|-|\n".to_owned() + &"|c|d|\n".repeat(n))),
        ("table with short rows", "commonmark_x", Box::new(|n| "|a".repeat(n) + "|\n" + &"|-".repeat(n) + "|\n" + &"|b|\n".repeat(n))),
        ("definition lists", "commonmark_x", Box::new(|n| "a\n: b\n\n".repeat(n))),
        ("definitions after footnote definitions", "commonmark_x", Box::new(|n| "a\n\n".to_owned() + &"[^x]: y\n\n".repeat(n / 2) + &": b\n\n- c\n\n".repeat(n / 2))),
        ("many headings", "commonmark_x", Box::new(|n| "# a\n".repeat(n))),
        ("emoji-like", "commonmark_x", Box::new(|n| ":a".repeat(n))),
        ("bare urls", "gfm", Box::new(|n| "http://a.b/c.d.e ".repeat(n))),
        ("email-like", "gfm", Box::new(|n| "a.b.c.d.e.f ".repeat(n) + "@x.y")),
        ("nested lists of quotes", "commonmark_x", Box::new(|n| (0..n.min(3000)).map(|i| "> ".repeat(i % 50) + "- a\n").collect())),
        // found 2026-11-06 (a random search: atoms repeated, at two sizes)
        ("paragraphs before fenced code (pfm)", "pfm", Box::new(|n| "a\n```\nb\n```\n".repeat(n))),
        ("paragraphs before HTML blocks (pfm)", "pfm", Box::new(|n| "a\n<div>\n\n".repeat(n))),
        ("definition lists between headings", "commonmark_x", Box::new(|n| "# h\n\nterm\n: def\n\n".repeat(n / 2))),
        ("open span tags, then closing brackets", "pfm", Box::new(|n| "<span>".repeat(n) + &"]".repeat(n))),
        ("brackets under open span tags", "pfm", Box::new(|n| "[".repeat(n) + &"<span>".repeat(n) + &"]".repeat(n))),
        ("span closers over open brackets", "pfm", Box::new(|n| "<span>".to_owned() + &"[a".repeat(n) + "[b" + &"</span>".repeat(n) + "]")),
        ("bare www after underscores", "gfm", Box::new(|n| "www_".repeat(n))),
        ("bare email names, no domain", "gfm", Box::new(|n| "a.".repeat(n) + "@" + &"b_".repeat(n))),
        ("wikilink openers", "commonmark_x+wikilinks_title_after_pipe", Box::new(|n| "[-[".repeat(n))),
        ("wikilink openers, one closer", "commonmark_x+wikilinks_title_before_pipe", Box::new(|n| "[[a".repeat(n) + "]")),
        ("short subsuperscripts past other delimiters", "pfm+mark+short_subsuperscripts", Box::new(|n| "=[@a1".repeat(n) + &"w:~".repeat(n))),
        ("definition markers after footnote definitions", "commonmark_x", Box::new(|n| "\\[\nTerm\n: \n[^1]: ".repeat(n / 2))),
        // the review of 2026-11 (DESIGN.md, "The review")
        ("abbreviations", "pfm", Box::new(|n| "Mr. x ".repeat(n))),
        ("citations before nested brackets", "pfm", Box::new(|n| "@k\n[;".repeat(n) + &"]".repeat(n))),
        ("notes that name the next note twice", "gfm", Box::new(|n| {
            let k = n / 20;
            "x[^1]\n\n".to_owned() + &(1..k).map(|i| format!("[^{i}]: a[^{}][^{}]\n\n", i + 1, i + 1)).collect::<String>() + &format!("[^{k}]: z")
        })),
        ("reference definitions before lines that could start a block", "pfm", Box::new(|n| (0..n / 8).map(|i| format!("[a{i}]: /u\n(t)\n")).collect())),
        ("a reference definition's unclosed title", "pfm", Box::new(|n| "[a]: /u \"t\n".to_owned() + &"# x\n".repeat(n / 4))),
        ("a grid table's short lines, then a long one", "pfm", Box::new(|n| "+---+\n".to_owned() + &"| a |\n".repeat(n / 8) + "|" + &"x".repeat(n / 8))),
        ("a pipe table row of backticks", "pfm", Box::new(|n| "| a |\n|---|\n| ".to_owned() + &"`".repeat(n) + " |")),
        ("a pipe table row of backtick runs", "pfm", Box::new(|n| {
            let k = ((2 * n) as f64).sqrt() as usize;
            "| a |\n|---|\n| ".to_owned() + &(1..k).map(|i| "`".repeat(i) + " ").collect::<String>() + "|"
        })),
        // commonmark_x's attributes, on in pfm since 2026-12-16, where they
        // meet pfm's own syntax
        ("attributes after raw TeX, citations and math (pfm)", "pfm", Box::new(|n| "\\x{a}{.b [@c]{.d $e${.f ".repeat(n / 4))),
        ("attributes after table captions, unclosed (pfm)", "pfm", Box::new(|n| "| a |\n|---|\n\n: c {.d \n\n".repeat(n / 24))),
        ("braces in a code block's info string", "pfm", Box::new(|n| "```x".to_owned() + &"{a=b".repeat(n / 4) + " !}\nc\n```")),
        ("classes", "commonmark_x", Box::new(|n| "::: {".to_owned() + &(0..n / 8).map(|i| format!(".c{i} ")).collect::<String>() + "}\nx\n:::")),
        ("attribute lines before a paragraph", "commonmark_x", Box::new(|n| (0..n / 8).map(|i| format!("{{.c{i}}}\n")).collect::<String>() + "x")),
        ("east asian line breaks", "commonmark+east_asian_line_breaks", Box::new(|n| "中\n".repeat(n / 4))),
        ("percent comments in unclosed math", "commonmark_x", Box::new(|n| "$%".repeat(n))),
        ("display math whose closers are in comments", "commonmark_x", Box::new(|n| "$$\n%".repeat(n))),
        ("math openers in comments", "commonmark_x", Box::new(|n| "$a\n".to_owned() + &"%$b\n".repeat(n))),
        ("math, then a comment to the far line end", "commonmark_x", Box::new(|n| "$a%".repeat(n) + "\n")),
        ("div fences in code that never closes", "pfm", Box::new(|n| "::: a\n```x\n:::\n".repeat(n / 16))),
        ("div fences in a code block", "pfm", Box::new(|n| "::: a\n```\n".to_owned() + &":::\n".repeat(n / 4) + "```\n:::")),
        ("div fences after comments that never close", "pfm", Box::new(|n| "::: a\n<!--\n:::\n".repeat(n / 16))),
        ("div fences in display math that never closes", "pfm", Box::new(|n| "::: a\n$$\nx\n:::\n".repeat(n / 16))),
        ("hash list markers", "pfm", Box::new(|n| "#. a\n".repeat(n / 5) + &"(#) b\n#) c\n".repeat(n / 10))),
        // what references copy is bounded (DESIGN.md, deviation 16)
        ("a note referred to again and again", "commonmark_x", Box::new(|n| "\n---\n[^a]".repeat(n / 15) + &"::: a".repeat(n / 15))),
        ("a long destination referred to again and again", "commonmark", Box::new(|n| "[a] ".repeat(n / 8) + "\n\n[a]: /" + &"u".repeat(n / 2))),
        ("TeX commands and a comment without a line ending", "pfm", Box::new(|n| r"a\foo%b".repeat(n / 7))),
        ("braces in a word", "commonmark_x", Box::new(|n| "{".repeat(n))),
        ("braces in a word, closed", "commonmark_x", Box::new(|n| "{".repeat(n) + "}")),
        ("hashes in a word", "commonmark_x", Box::new(|n| "a".to_owned() + &"#".repeat(n))),
        ("hashes in a heading", "commonmark_x", Box::new(|n| "# a".to_owned() + &"#".repeat(n) + "b")),
        ("dots in a word", "commonmark_x", Box::new(|n| "a".to_owned() + &".".repeat(n))),
        ("aliases of aliases", "commonmark_x", Box::new(|n| {
            let lines = (n / 2000).min(40);
            "---\na0: &a0 [x, x, x, x, x, x, x, x, x, x]\n".to_owned()
                + &(1..lines).map(|i| format!("a{i}: &a{i} [{}]\n", vec![format!("*a{}", i - 1); 10].join(", "))).collect::<String>()
                + "---\n\ntext"
        })),
        ("closing fences of nested divs", "commonmark_x", Box::new(|n| ":::: a\n".repeat(100) + &"::: b\n".repeat(20) + &"> :::\n".repeat(n / 6))),
        // (each key was compared with every key before it, 2026-12-11)
        ("a metadata block of many keys", "commonmark_x", Box::new(|n| "---\n".to_owned() + &(0..n / 16).map(|i| format!("k{i}: v {i}\n")).collect::<String>() + "---\n\nx\n")),
        // (a line block's line: is the last one empty? 2026-12-17)
        ("a line block's long line, then continuations", "pfm", Box::new(|n| "| ".to_owned() + &"a".repeat(n / 2) + &"\n  b".repeat(n / 8))),
        // (only an HTML block's tags make a div, 2026-12-17)
        ("div tags in raw fences", "pfm", Box::new(|n| "```{=html}\n<div>\n```\n\n".repeat(n / 24))),
    ]
}
