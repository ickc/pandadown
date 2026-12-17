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

Characters that have a decomposition (an accent) are the letter; those that have none, such as the letters of Cyrillic and Han, symbols and ligatures, are dropped; a heading left with nothing, or with no letter, gets `section`. As without the extension, leading digits are dropped and the other rules are as usual:

```````````````````````````````` example checked
# Ørsted Łódź Đà

# 日本語 title

# 123 Ünï

# Привет мир

# ½ ² ™ © ﬁ ａｂｃ

# Café au lait!
.
<h1 id="rsted-odz-a">Ørsted Łódź Đà</h1>
<h1 id="title">日本語 title</h1>
<h1 id="uni">123 Ünï</h1>
<h1 id="section">Привет мир</h1>
<h1 id="section-1">½ ² ™ © ﬁ ａｂｃ</h1>
<h1 id="cafe-au-lait">Café au lait!</h1>
````````````````````````````````

An emoji is its name:

```````````````````````````````` example
# Gems :gem: x
.
<h1 id="gems-gem-x">Gems <span class="emoji" data-emoji="gem">💎</span> x</h1>
````````````````````````````````

A heading's own identifier is kept as written, and an implicit reference to a heading, `[Résumé]`, links to its ASCII identifier:

```````````````````````````````` example checked
# Ünï {#Ünï}

# Résumé

[Résumé] and [Ünï]
.
<h1 id="Ünï">Ünï</h1>
<h1 id="resume">Résumé</h1>
<p><a href="#resume">Résumé</a> and <a href="#Ünï">Ünï</a></p>
````````````````````````````````

Off (pfm's default), the identifier keeps its letters, lower-cased, with their accents:

```````````````````````````````` example checked oracle=markdown format=pfm
# Ünïcode Ä

# 日本語 title

# Привет мир
.
<h1 id="ünïcode-ä">Ünïcode Ä</h1>
<h1 id="日本語-title">日本語 title</h1>
<h1 id="привет-мир">Привет мир</h1>
````````````````````````````````
