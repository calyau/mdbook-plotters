# Asset lifecycle

The preprocessor resolves inputs against the original chapter path and
computes URLs against the rendered chapter path. It validates every
figure and known destination before installing any files. Each file is
staged beside its destination and installed without replacement. An
ownership marker records the expected SVG and JSON digests. Matching
existing files require a matching marker and matching bytes.

Installation is atomic per file. An interrupted installation may leave
a reservation requiring inspection. Concurrent builds may fail on a
conflicting reservation. The implementation checks path components for
symlinks before writing, but assumes other processes do not replace
directories during the check and installation. Use an isolated staging
tree when other processes may modify the source. Earlier generated
versions are retained. The plugin never cleans unrelated files.
