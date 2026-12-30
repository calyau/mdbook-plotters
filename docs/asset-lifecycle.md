# Asset lifecycle

The preprocessor resolves inputs against the original chapter path and
computes URLs against the rendered chapter path. It validates every
figure and known destination before installing any files. Each file is
staged beside its destination and installed without replacement. An
ownership marker records the expected SVG and JSON digests, plus the PNG
digest for EPUB assets. Matching
existing files require a matching marker and matching bytes.

Installation is atomic per file. An interrupted installation may leave
a reservation requiring inspection. Concurrent builds may fail on a
conflicting reservation. The implementation checks path components for
symlinks before writing, but assumes other processes do not replace
directories during the check and installation. Use an isolated staging
tree when other processes may modify the source. Earlier generated
versions are retained. The plugin never cleans unrelated files.

Each generated stem has a .svg, .json and .owner file. EPUB stems also have a
.png file. HTML and EPUB stems are distinct. For HTML, mdBook copies
these files from the source tree into the HTML output. The owner marker
contains the expected content digests. Old stems remain in the source
and may be copied to the output even when no page links to them.

Named temporary files commonly have mode 0600 on macOS. Check modes on
the actual published copy and choose permissions appropriate for the
server account. The plugin does not chmod author files. The source and
projection may expose different information. Private original inputs in
configured data-dirs outside src are not copied by mdBook, while their
plotted values and logical source names appear in the JSON projection.
