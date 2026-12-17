## Bare URIs (extension)

`autolink_bare_uris` (off in pfm) makes a URI or an email address in
text a link, as commonmark_x's extension does (`../ext/autolinks.md`,
GitHub's extended autolinks). As an autolink in angle brackets
(`core.md`, "Autolinks"), the link has the class `uri`, or `email` for an
email address, as in pandoc's markdown. The expected outputs are `pandoc
-f commonmark_x+autolink_bare_uris`'s (its links have no class: an AST
convention, DESIGN.md, "The AST conventions"), but for the one of
DEVIATIONS.md, 47.

```````````````````````````````` example
See http://example.com/a, or write to foo@bar.baz.
.
<p>See <a href="http://example.com/a">http://example.com/a</a>, or write to <a href="mailto:foo@bar.baz">foo@bar.baz</a>.</p>
````````````````````````````````

Which text is a link is commonmark-hs's extension's: `www.` and a domain
is one, with `http://` before it in the destination; pandoc's markdown
takes only a scheme and an email address, and pandoc 3.14's commonmark_x
puts the link inside a second one of class `uri` (DEVIATIONS.md, 47). pfm's AST:

```````````````````````````````` example deviation native 47
Visit www.commonmark.org.
.
<p>Visit <a href="http://www.commonmark.org">www.commonmark.org</a>.</p>
.
[ Para
    [ Str "Visit"
    , Space
    , Link
        ( "" , [] , [] )
        [ Str "www.commonmark.org" ]
        ( "http://www.commonmark.org" , "" )
    , Str "."
    ]
]
````````````````````````````````

A URI begins with `http://`, `https://` or `ftp://` in lower case (other schemes, and capitals, are text), and is a link where a word begins; after a letter or digit it is text. It ends before a space or `<`, and trailing punctuation is not part of it (`?` `!` `.` `,` `:` `;` `*` `_` `~`; a `)` only when no `(` is open in it):

```````````````````````````````` example
http://a.b/c. (http://a.b/c) http://a.b/c, http://a.b/c: http://a.b/c?
irc://h/c file:///tmp/x HTTP://A.B xhttp://a.b ssh://a.b
a http://a.b/(c) and http://a.b/c) and http://a.b/c(d
.
<p><a href="http://a.b/c">http://a.b/c</a>. (<a href="http://a.b/c">http://a.b/c</a>) <a href="http://a.b/c">http://a.b/c</a>, <a href="http://a.b/c">http://a.b/c</a>: <a href="http://a.b/c">http://a.b/c</a>?
irc://h/c file:///tmp/x HTTP://A.B xhttp://a.b ssh://a.b
a <a href="http://a.b/(c)">http://a.b/(c)</a> and <a href="http://a.b/c">http://a.b/c</a>) and <a href="http://a.b/c(d">http://a.b/c(d</a></p>
````````````````````````````````

A host needs a dot (`http://b` is text). A port, a path, a query, a fragment and a `"` are part of the link; a `&amp;` is not read as an entity, its text is kept as written:

```````````````````````````````` example
http://b and http://a.b:80/c?x=1&y=2#f and http://a.b/c"d
http://a.b/c&amp;d and http://a.b/c&amp;
.
<p>http://b and <a href="http://a.b:80/c?x=1&amp;y=2#f">http://a.b:80/c?x=1&amp;y=2#f</a> and <a href="http://a.b/c&quot;d">http://a.b/c"d</a>
<a href="http://a.b/c&amp;amp;d">http://a.b/c&amp;amp;d</a> and <a href="http://a.b/c">http://a.b/c</a>&amp;</p>
````````````````````````````````

An email address is a name, `@` and a domain with a dot, and it is not followed by `-` or `_` where the domain ends. `mailto:` before it is text; `@` alone starts nothing:

```````````````````````````````` example
x@y.z. and x.y+z@a-b.c.d and x@y and x@y.z- and x@y-.z and mailto:x@y.z
.
<p><a href="mailto:x@y.z">x@y.z</a>. and <a href="mailto:x.y+z@a-b.c.d">x.y+z@a-b.c.d</a> and x@y and x@y.z- and x@y-.z and mailto:<a href="mailto:x@y.z">x@y.z</a></p>
````````````````````````````````

`www.` and a domain (one label is enough) is a link to `http://` and it, ending as a URI does:

```````````````````````````````` example deviation native 47
www.a.b and (www.a.b/c(d)) and www.a.b/c?x=1. and www.a and Awww.a.b
.
<p><a href="http://www.a.b">www.a.b</a> and (<a href="http://www.a.b/c(d)">www.a.b/c(d)</a>) and <a href="http://www.a.b/c?x=1">www.a.b/c?x=1</a>. and <a href="http://www.a">www.a</a> and Awww.a.b</p>
.
[ Para
    [ Link
        ( "" , [] , [] )
        [ Str "www.a.b" ]
        ( "http://www.a.b" , "" )
    , Space
    , Str "and"
    , Space
    , Str "("
    , Link
        ( "" , [] , [] )
        [ Str "www.a.b/c(d)" ]
        ( "http://www.a.b/c(d)" , "" )
    , Str ")"
    , Space
    , Str "and"
    , Space
    , Link
        ( "" , [] , [] )
        [ Str "www.a.b/c?x=1" ]
        ( "http://www.a.b/c?x=1" , "" )
    , Str "."
    , Space
    , Str "and"
    , Space
    , Link
        ( "" , [] , [] )
        [ Str "www.a" ]
        ( "http://www.a" , "" )
    , Space
    , Str "and"
    , Space
    , Str "Awww.a.b"
    ]
]
````````````````````````````````

In the text of a link, a bare URI or email address is a link too, as commonmark_x reads it: a link in a link, which HTML writes as a span (#89):

```````````````````````````````` example
[http://a.b](/u) and [www.a.b](/u) and [x d@e.f](/u)
.
<p><a href="/u"><span>http://a.b</span></a> and <a href="/u"><span>www.a.b</span></a> and <a href="/u">x <span>d@e.f</span></a></p>
````````````````````````````````

Where a link cannot be, there is none: in a code span, in code blocks, and in an image's description, which holds the text. In emphasis, a block quote and a list a bare link is read as anywhere, and a link ends before the closing `*`, `_` or `~~`:

```````````````````````````````` example
`http://a.b` and <http://a.b> and ![http://a.b](/i.png)

```
http://a.b
```

**http://a.b** *http://a.b* _http://a.b/c_ ~~http://a.b~~

> http://a.b/c
> d@e.f

- www.a.b
.
<p><code>http://a.b</code> and <a href="http://a.b">http://a.b</a> and <img src="/i.png" alt="http://a.b" /></p>
<pre><code>http://a.b</code></pre>
<p><strong><a href="http://a.b">http://a.b</a></strong> <em><a href="http://a.b">http://a.b</a></em> <em><a href="http://a.b/c">http://a.b/c</a></em> <del><a href="http://a.b">http://a.b</a></del></p>
<blockquote>
<p><a href="http://a.b/c">http://a.b/c</a>
<a href="mailto:d@e.f">d@e.f</a></p>
</blockquote>
<ul>
<li><a href="http://www.a.b">www.a.b</a></li>
</ul>
````````````````````````````````
