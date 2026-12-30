# 0002: Draw terminal output with half blocks and explicit colors

## Status

Accepted.

## Context

A terminal cell is about twice as tall as it is wide, and the colors of a terminal belong to the user's theme. A code
must stay square, fit on screen and have dark modules on a light field to scan reliably.

## Decision

Each character holds two vertically stacked modules using `▀`, `▄`, `█` and space. Blocks are drawn for light modules.
When stdout is a terminal and `NO_COLOR` is unset, each line is wrapped in white-on-black from the 256-color cube,
which themes do not usually remap. Otherwise the output is plain text that assumes a dark background, and `--invert`
handles a light one.

## Alternatives

- Two characters per module: square and simple, but twice the width and height.
- Braille patterns: denser, but the dots leave gaps that hurt scanning and depend heavily on the font.
- Query the terminal for its background color: not supported consistently, and adds a round trip for every run.
- Terminal image protocols: only some emulators implement them.

## Consequences

A code takes about half as many rows as columns. Fonts or line spacing that leave gaps between rows can still make a
code hard to scan; writing a file avoids that.
