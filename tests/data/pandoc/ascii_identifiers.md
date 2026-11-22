## ASCII identifiers (extension)

With `ascii_identifiers` (off in pfm), an automatic identifier keeps
only ASCII: a letter with an accent is the letter, and a character with
no ASCII look-alike is dropped. The expected outputs are `pandoc -f
markdown+ascii_identifiers-latex_macros`'s.

```````````````````````````````` example checked
# Ünïcode Ä

# Ünicode A

# 中文

# Ünïcode Ä
.
<h1 id="unicode-a">Ünïcode Ä</h1>
<h1 id="unicode-a-1">Ünicode A</h1>
<h1 id="section">中文</h1>
<h1 id="unicode-a-2">Ünïcode Ä</h1>
````````````````````````````````

```````````````````````````````` example checked
# Œuvre ß æ ø

# Ça va? — oui
.
<h1 id="uvre---">Œuvre ß æ ø</h1>
<h1 id="ca-va-oui">Ça va? — oui</h1>
````````````````````````````````
