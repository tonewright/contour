# Report a security issue

This policy covers `main` and the latest release.

1. Open [Contour security](https://github.com/tonewright/contour/security) and select
   **Report a vulnerability** if available.
2. Include the revision, Rust version, target architecture, affected function and observed impact.
   Supply a small synthetic example. Remove personal data, credentials, local paths and private meshes.
3. If the reporting button is unavailable, contact a maintainer privately or
   [request a private contact](https://github.com/tonewright/contour/issues/new?template=issue.yml&title=Private%20contact%20request).
   The request and your username are visible to everyone who can read the repository.
   Wait for a private channel before sharing details.
   In the issue form, choose **Other** and write only “Please provide a private way to contact a maintainer.”

Keep sensitive information out of public issues, pull requests and CI output. Maintainers coordinate
fixes, regression tests and downstream notifications privately.

## Handling untrusted geometry

Applications that read files should limit allocations, check lengths and indices, and validate
numeric ranges before calling Contour. See [Validating geometry](docs/VALIDATION.md).
