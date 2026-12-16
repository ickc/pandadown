## old_dashes

With `old_dashes` (off in pfm) and smart, `--` is an em dash and `-` before a digit an en dash.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example checked
a - b 5-7 a--b a---b -1 a----b
.
<p>a - b 5–7 a—b a—-b –1 a——b</p>
````````````````````````````````
