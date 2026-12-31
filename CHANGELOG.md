# Changelog

## 0.1.0

The first release of mdbook-plotters turns a `plotters` fence into a
scientific figure in an mdBook chapter.

- Plot JSON observations as points, lines or both. Use a Mathscribe calculation
  to derive a series, mark a threshold crossing or label a pair of observations.
- Align panels on a shared axis and set colours, fonts and dimensions across
  the book. Individual figures can override the book theme.
- Give HTML readers a scalable SVG, a downloadable JSON projection and a
  table of plotted values. EPUB readers get a local PNG and static tables.
- Publish an equation from the same expression used for the plot. The optional
  mdbook-mathscribe preprocessor lets prose and figures share a calculation.

The [author guide](docs/author-guide.md) walks through the examples and the
`finalize-epub` step. Use mdBook 0.5.4 and, for EPUB, mdbook-epub 0.5.4.
Building the plugin requires Rust 1.95 or newer. Building the EPUB renderer
requires Rust 1.96 or newer.
