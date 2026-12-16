## Bare URIs (extension)

`autolink_bare_uris` (off in pfm) makes a URI or an email address in
text a link, as commonmark_x's extension does (`../ext/autolinks.md`,
GitHub's extended autolinks). As an autolink in angle brackets
(`core.md`, "Autolinks"), the link has the class `uri`, or `email` for an
email address, as in pandoc's markdown. The expected outputs are `pandoc
-f markdown+autolink_bare_uris-latex_macros`'s.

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
