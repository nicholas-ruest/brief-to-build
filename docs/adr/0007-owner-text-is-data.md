# ADR 0007: Owner text is data, never structure or commands
Status: accepted

**Context.** A brief may contain markup, shell commands or instructions aimed at an agent.
**Options.** Trust Markdown; strip content; escape it.
**Decision.** DOM text nodes only; Markdown control characters and HTML escaped; newlines collapsed; the packet tells the implementer not to run quoted commands. Nothing is executed.
**Consequences.** Markdown formatting typed by the owner appears literally. Escaping cannot stop an agent from being persuaded by plain prose, so review the packet before handing it over.
**Evidence.** `owner_text_cannot_forge_structure` in `btb-packet`.
