# Report a security issue

This policy covers `main` and the latest release.

1. Open [Contour security](https://github.com/tonewright/contour/security) and select
   **Report a vulnerability** if available.
2. Include the revision, Rust version, target architecture, affected function and observed impact.
   Supply a small synthetic example. Remove personal data, credentials, local paths and private meshes.
3. If the reporting button is unavailable, contact a maintainer privately or
   [request a private contact](https://github.com/tonewright/contour/issues/new?template=contact.md).
   The request and your username are visible to everyone who can read the repository.
   Leave the template unchanged and wait for a private channel before sharing details.

Keep sensitive information out of public issues, pull requests and CI output. Maintainers coordinate
fixes, regression tests and downstream notifications privately.

## Handling untrusted geometry

Applications that read files should limit allocations, check lengths and indices, and validate
numeric ranges before calling Contour. See [Validating geometry](docs/VALIDATION.md).
