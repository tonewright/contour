# Security reporting

For a security issue in Contour, contact a Tonewright repository administrator privately through an
existing team channel. If needed, contact a different organization owner. Keep sensitive details out
of issues, pull requests, CI output and public discussions.

Include the revision, Rust version, target architecture, affected function and observed impact.
Prefer a minimal synthetic input. Remove model data, private paths, credentials and personal information.
Maintainers can coordinate a fix, regression test and downstream updates privately.

Contour expects validated geometry. Consumers reading untrusted files should bound allocations and
work, validate indices and slice sizes, and check numeric ranges before calling the library.
See the [input contract](docs/BOUNDARIES.md).
