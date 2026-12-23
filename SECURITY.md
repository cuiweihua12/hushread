# Security Policy

## Supported versions

Only the latest released version is actively supported. Security fixes are shipped
in a new release rather than back-ported to older tags.

| Version | Supported |
| ------- | --------- |
| latest  | ✅        |
| older   | ❌        |

## Reporting a vulnerability

Please **do not** report security issues through public issues or pull requests.

Instead, use GitHub's private vulnerability reporting on this repository
(the **Security** tab → *Report a vulnerability*). Include:

- a description of the issue and its impact,
- steps to reproduce, or a minimal proof of concept,
- the affected version and platform.

You can expect an acknowledgement within a few days. We will keep you updated on
the fix and coordinate a disclosure timeline with you.

## Scope

This project is a desktop reader that only touches files the user explicitly
opens. It performs no network requests and stores nothing beyond a local
`hushread_config.json` next to the executable. Reports that match this scope are
most valuable — for example, unsafe file handling, path traversal, or anything
that could cause code execution when opening a crafted book file.
