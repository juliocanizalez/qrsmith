# 0001: Encode with the qrcode crate, and force byte mode for non-ASCII input

## Status

Accepted.

## Context

QR encoding covers segment modes, Reed-Solomon error correction, interleaving and mask selection. It is well
specified, easy to get subtly wrong, and not what this tool is about.

The `qrcode` crate also picks the most compact segment modes automatically. One of them is Kanji mode, which it
selects whenever consecutive bytes look like Shift-JIS pairs. UTF-8 Japanese text often does. The bytes survive, but a
scanner is entitled to read a Kanji segment as Shift-JIS: when tried with Apple's Vision framework, a code for
`ああああああああ` built this way decoded as unrelated characters.

## Decision

Use `qrcode` with default features off. ASCII input uses its automatic mode selection. Any other input is written as a
single byte segment into the smallest version that holds it.

## Alternatives

- Write an encoder: a large amount of code to maintain for no user benefit.
- Use automatic mode selection for all input: smaller codes, but wrong text on the screen of whoever scans it.
- Add an ECI header declaring UTF-8: more explicit, but support for ECI differs between scanners.
- Use the crate's image and SVG renderers: they bring an image library for two small output formats that are a few
  lines each over `png` and string formatting.

## Consequences

Non-ASCII codes can be slightly larger than the theoretical minimum. A test reads the mode indicator from the
generated symbol and fails if Kanji mode comes back.
