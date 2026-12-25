-- pandadown as a pandoc reader: pandoc reads with pandadown, then does the rest
-- (filters, --citeproc, every writer).
--
--     pandoc -f pandadown.lua+smart-citations --citeproc -o out.docx in.md
--
-- pandadown reads pfm (commonmark_x with pandoc's markdown's extensions
-- that commonmark_x lacks: pandadown's DESIGN.md), with the extensions
-- pandoc is given; pfm has markdown's 74 and commonmark's `attributes`,
-- with markdown's defaults but commonmark_x's dialect (the four dialect
-- rules off, lists_without_preceding_blankline on), commonmark_x's alerts,
-- emoji and attributes on, and no simple or multiline tables, which pfm
-- doesn't read. pfm's own extensions are on unless turned off:
-- table_width_attributes (tables' widths from a `widths` attribute),
-- grid_tables_x (bodies and attributes in grid tables) and
-- table_captions_x (short captions, captions of several blocks),
-- smart_x (primes after digits, `33"`) and escaped_spaces (`\ ` a no-break
-- space, as markdown reads it); its table_syntax (each table's
-- `table-syntax`, `pipe` or `grid`) and source_syntax (the labels of
-- notes, links and examples) are off unless turned on. The
-- `pandadown` command must be on PATH, or named
-- by the environment variable PANDADOWN. It hands pandoc the document as
-- pandoc's JSON. The input files' names are passed on (`--source`), for
-- rebase_relative_paths and each file's metadata block.

Extensions = {
  abbreviations = 'disable',
  alerts = 'enable',
  all_symbols_escapable = 'disable',
  angle_brackets_escapable = 'disable',
  ascii_identifiers = 'disable',
  attributes = 'enable',
  auto_identifiers = 'enable',
  autolink_bare_uris = 'disable',
  backtick_code_blocks = 'enable',
  blank_before_blockquote = 'disable',
  blank_before_header = 'disable',
  bracketed_spans = 'enable',
  citations = 'enable',
  definition_lists = 'enable',
  east_asian_line_breaks = 'disable',
  emoji = 'enable',
  escaped_line_breaks = 'enable',
  example_lists = 'enable',
  fancy_lists = 'enable',
  fenced_code_attributes = 'enable',
  fenced_code_blocks = 'enable',
  fenced_divs = 'enable',
  footnotes = 'enable',
  four_space_rule = 'disable',
  gfm_auto_identifiers = 'disable',
  grid_tables = 'enable',
  gutenberg = 'disable',
  hard_line_breaks = 'disable',
  header_attributes = 'enable',
  table_attributes = 'enable',
  ignore_line_breaks = 'disable',
  implicit_figures = 'enable',
  implicit_header_references = 'enable',
  inline_code_attributes = 'enable',
  inline_notes = 'enable',
  intraword_underscores = 'enable',
  latex_macros = 'enable',
  line_blocks = 'enable',
  link_attributes = 'enable',
  lists_without_preceding_blankline = 'enable',
  literate_haskell = 'disable',
  mark = 'disable',
  markdown_attribute = 'disable',
  markdown_in_html_blocks = 'enable',
  mmd_header_identifiers = 'disable',
  mmd_link_attributes = 'disable',
  mmd_title_block = 'disable',
  multiline_tables = 'disable',
  native_divs = 'enable',
  native_spans = 'enable',
  old_dashes = 'disable',
  pandoc_title_block = 'enable',
  pipe_tables = 'enable',
  raw_attribute = 'enable',
  raw_html = 'enable',
  raw_tex = 'enable',
  rebase_relative_paths = 'disable',
  short_subsuperscripts = 'disable',
  shortcut_reference_links = 'enable',
  simple_tables = 'disable',
  smart = 'enable',
  space_in_atx_header = 'enable',
  spaced_reference_links = 'disable',
  startnum = 'enable',
  strikeout = 'enable',
  subscript = 'enable',
  superscript = 'enable',
  task_lists = 'enable',
  table_captions = 'enable',
  tex_math_dollars = 'enable',
  tex_math_double_backslash = 'disable',
  tex_math_single_backslash = 'disable',
  wikilinks_title_after_pipe = 'disable',
  wikilinks_title_before_pipe = 'disable',
  yaml_metadata_block = 'enable',
  table_width_attributes = 'enable',
  grid_tables_x = 'enable',
  table_captions_x = 'enable',
  smart_x = 'enable',
  escaped_spaces = 'enable',
  table_syntax = 'disable',
  source_syntax = 'disable',
}

local function format(opts)
  local f = { 'pfm' }
  for name in pairs(Extensions) do
    f[#f + 1] = (opts.extensions:includes(name) and '+' or '-') .. name
  end
  return table.concat(f)
end

function Reader(input, opts)
  local pandadown = os.getenv('PANDADOWN') or 'pandadown'
  local args = {
    '-f', format(opts), '-t', 'json',
    '--tab-stop', tostring(opts.tab_stop),
    '--columns', tostring(opts.columns),
  }
  -- pandoc ends each source with a line ending and then adds one more,
  -- which a fenced code block left open would keep as a blank line: the
  -- last one is taken off
  local text = tostring(input):gsub('\n\n$', '\n')
  -- each file and the line it begins at
  local line = 1
  for _, source in ipairs(input) do
    args[#args + 1] = string.format('--source=%d:%s', line, source.name)
    line = line + select(2, source.text:gsub('\n', ''))
  end
  return pandoc.read(pandoc.pipe(pandadown, args, text), 'json')
end
