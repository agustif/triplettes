Triplettes Core Spec v 1.0

1  Document structure

@triplettes 1.0 [+flag …]        # required – first non-blank line
@prefix <alias> = <IRI>          # 0‒∞ header lines (optional)
[@crc32 <hex8>]                  # optional integrity blocks every N lines
<subject> | <predicate> | <object>   # data triples (1 fact = 1 line)

After the last header line every physical line is an independent triple.

Note: The DSL layer provides "config-file mode" which allows shorthand syntax with implied root subject, but Core always requires explicit subjects.

⸻

2  Header lines

Directive	Syntax	Rules
Version	@triplettes 1.0 | @tt 1.0	• must be line #1  • 1.x = backward-compatible minor additions
Flags	+crc +meta …	Future opt-ins; unknown ⇒ ignore
Prefix table	@prefix p = https://schema.org/	• only before first triple  • alias = A-Za-z0-9_+  • duplicates forbidden
CRC block	@crc32 deadbeef	Hex 32-bit of previous N triple lines (N chosen by producer)
Root subject (DSL only)	@root app.settings	• sets root subject for key|value shorthand (default: config)


⸻

3  Triple line

<subject> | <predicate> | <object>

Exactly two U+007C PIPEs. One optional ASCII space on each side is canonical but not required when parsing.

3.1  Field grammar (UTF-8)
	•	Subject & predicate → arbitrary UTF-8 except | and unescaped \n
	•	Object → arbitrary UTF-8; may encode scalars with wrappers (see §4)

3.2  Escaping

Sequence	Expands to
\\	\
|	`
\n	LF (U+000A)

Parser performs only these three replacements.

⸻

4  Typed object literals

To keep Core parser simple, types are signalled by wrapper functions around the raw string value:

i(42)          # integer
f(3.14)        # float
b(true)        # boolean (rare – bare `true`/`false` already OK)
d(2025-05-26)  # date (ISO-8601)
dt(2025-05-26T08:15:00Z)  # datetime
uuid(550e…)

Wrappers are case-sensitive ASCII, no nesting allowed.

4.1  Type coercion behavior

By default, Triplettes Core follows strict type coercion rules:
- Explicit wrappers (i(), f(), etc.) are always honored
- Bare `true` and `false` are automatically coerced to boolean values
- Bare `null` is automatically coerced to a null value
- All other values remain as strings, ensuring perfect round-trip fidelity

This strict behavior guarantees that parsing and serializing a triple will 
always produce identical results, avoiding subtle data corruption or type 
changes. Implementations may optionally provide an "implicit-numbers" mode for 
convenience, but should default to strict behavior.

⸻

5  Line independence guarantee
	•	A core consumer never needs previous or future lines to parse the current line.
	•	Producers may chunk, sort, or concatenate streams arbitrarily.
	•	Random seek: consumers may begin at any byte offset after verifying they are positioned at the start of a line.

⸻

6  Formal grammar (ABNF)

TRI-STREAM  = VERSION HEADER* TRIPLE*
VERSION     = "@triplettes" SP DIGIT "." DIGIT *( SP FLAG ) LF
HEADER      = ( PREFIX / CRC ) LF
PREFIX      = "@prefix" 1*ALPHA SP "=" SP IRI
CRC         = "@crc32" SP 8HEXDIG
TRIPLE      = FIELD SP? "|" SP? FIELD SP? "|" SP? FIELD LF
FIELD       = *( CHAR / ESC )
ESC         = "\\" ( "\\" / "|" / "n" )
CHAR        = %x20-7E / UTF8_NONASCII

(Informal; a literal LF ends every logical line.)

⸻

7  Examples

@triplettes 1.0 +crc
@prefix s = https://schema.org/

user:42 | s:name  | "Ada Lovelace"
user:42 | s:email | "ada@example.com"
user:42 | s:age   | i(28)
@crc32 9e3779b9


7.1  DSL Author Mode Example (config-file shorthand)

@triplettes 1.0
@root app.settings

host | localhost
port | 8080
mode = production

# Compiles to Core:
# app.settings | host | localhost
# app.settings | port | 8080
# app.settings | mode | production


⸻

8  Media type & file extension
	•	MIME: application/x-triplettes
	•	File ext.: .tt  (Core)   .ttdsl (DSL author files)  .tts (Schema)
	•	Config files: .tt.conf (root-subject shorthand)

⸻

9  Versioning policy
	•	1.y → additive, backward-compatible extensions (new flags, new wrappers).
	•	2.0 → any breaking delimiter or escape change.

⸻

10  DSL Features (Author Mode Only)
	•	Root-subject shorthand: `key | value` or `key = value` → `<root> | key | value`
	•	Ditto tokens: `_` for repeated subject, `/` for repeated predicate
	•	Subject/predicate tuples: expansion to multiple triples
	•	Inline lists and objects: expanded to indexed predicates

11  Non-goals (v1.0 Core)
	•	No anchors/aliases, no indentation scopes, no late prefix declarations.
	•	No multi-line records (newline always terminates a triple).
	•	No contextual parsing (each line is self-contained).

⸻

© 2025 Triplettes Project — Apache 2.0
