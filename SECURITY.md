# Security policy

Please report security issues privately to the repository maintainers rather than publishing an exploit before a fix is available.

Cleanup code is security-sensitive: it must canonicalize paths, enforce explicit allowlists, reject path traversal and reparse-point escapes, and never delete system roots or arbitrary user-selected directories without a clear confirmation.
