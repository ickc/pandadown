## old_dashes

With `old_dashes` (off in pfm) and smart, `--` is an em dash and `-` before a digit an en dash.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example checked
a - b 5-7 a--b a---b -1 a----b
.
<p>a - b 5–7 a—b a—-b –1 a——b</p>
````````````````````````````````

A `-` is an en dash when a digit follows it, wherever it is: between numbers, after a word or a space, or at the start of the text. It is not when a letter, a space or the end follows; a `-` that starts a line then a digit may be a list marker only with a space after it (`-5` is text, `- 5` is a list):

```````````````````````````````` example checked
5-7 and 5 -7 and a-5 and x-1-2 and -5 and 1.5-2.5

5-a and 5- and a-b and a -b and a- b

- a
-5
.
<p>5–7 and 5 –7 and a–5 and x–1–2 and –5 and 1.5–2.5</p>
<p>5-a and 5- and a-b and a -b and a- b</p>
<ul>
<li>a
–5</li>
</ul>
````````````````````````````````

A run of hyphens is read from its start: `--` an em dash, `---` an em dash and a hyphen, and longer runs em dashes first:

```````````````````````````````` example checked
a -- b and a --- b and a-----b and a------b and --5 and 5--7
.
<p>a — b and a —- b and a——-b and a———b and —5 and 5—7</p>
````````````````````````````````

Where nothing is read, no dash is: in a code span, in math and after a backslash. A link's text is read as any text:

```````````````````````````````` example checked
`5-7` and $5-7$ and [5-7](/u) and 5\-7 and a \-1 and (1-2) and "1-2"
.
<p><code>5-7</code> and <span class="math inline">\(5-7\)</span> and <a href="/u">5–7</a> and 5-7 and a -1 and (1–2) and “1–2”</p>
````````````````````````````````

Off (pfm's default, with smart), `--` is an en dash and `---` an em dash and a `-` stays:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
5-7 and a--b and a---b
.
<p>5-7 and a–b and a—b</p>
````````````````````````````````
