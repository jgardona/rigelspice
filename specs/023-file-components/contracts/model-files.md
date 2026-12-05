# Contract: Reading Model Files

Input: a path, an optional `.lib` section, and a reader of files (injected).

Output: a list of parts (name, pins, parameters with defaults, text) and remarks about dropped lines.

- Names and directives ignore case; `+` continues a line; `*`, `;` and `$ ` comments are ignored.
- `.subckt name pin… [params:] [name=value…]`; nested subcircuits belong to their parent.
- `.include`, `.inc` and `.lib file section` are relative to the file that holds them.
- Only top-level `.subckt` blocks are listed as parts.

| Error | Message names |
|-------|---------------|
| file cannot be read | file, system reason |
| no `.subckt` found | file; if it holds `.model` lines, say to use a text block and **External** |
| block not closed | file, line |
| include cycle, depth over 10, over 16 MiB | file |
| refused content (research R5) | part, file, line |
| encrypted or binary content | file |

Errors never partly change the component.
