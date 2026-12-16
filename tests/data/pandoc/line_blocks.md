## Line blocks (extension)

With `line_blocks` (on in pfm), lines that begin with `|` and a space
are a `LineBlock`: each a line of its own, with the spaces after `| `
kept (as non-breaking spaces). A line that begins with a space goes on
the line before it; `|` alone is an empty line. A line block does not
interrupt a paragraph, and a pipe table's header comes first. These
examples exercise the rules of pandoc's MANUAL ("Line blocks"); the expected outputs are
`pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
| A heron stood in the shallows
| Still as a post in the rain.
|    The fish did not notice
|        Until it was late
| And the heron flew off again

| 14 Quay Lane
| Harbourtown, ZZ 00123
.
<div class="line-block">A heron stood in the shallows<br />
Still as a post in the rain.<br />
   The fish did not notice<br />
       Until it was late<br />
And the heron flew off again</div>
<div class="line-block">14 Quay Lane<br />
Harbourtown, ZZ 00123</div>
````````````````````````````````

```````````````````````````````` example checked
| The Honourable Society of Amateur Lighthouse Keepers Limited,
  Northern Branch.
| 14 Quay Lane
|
| *Harbourtown*, ZZ 00123
.
<div class="line-block">The Honourable Society of Amateur Lighthouse Keepers Limited, Northern Branch.<br />
14 Quay Lane<br />
<br />
<em>Harbourtown</em>, ZZ 00123</div>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|---|---|

| a | b |

text
| not a line block
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<div class="line-block">a | b |</div>
<p>text
| not a line block</p>
````````````````````````````````
