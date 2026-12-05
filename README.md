# Nahara's Apps Suite

## Introduction

We are slowly moving towards Rust for various reasons:

- The team behind Deno is pretty much "finished" with Deno Runtime, so now it is
  currently under life support (so basically no new features). That said, there
  is a possibility that Deno Runtime will ended up becoming part of OpenJS
  Foundation.

- Web-based technology, while does the job pretty well, is actually quite
  limiting for desktop-style applications. There are special capabilities that
  web API cannot fulfill (e.g. cross-application communication and GPU texture
  sharing).

- Chromium Embedding Framework (which is what we initially picked) takes quite a
  lot of space (about 1.5 GiB on GNU/Linux). It is also shipping unnecessary
  features and there seems to be no way of stripping them. Now you could agure
  that relying on webview (like Tauri) is probably fine, but things like Tauri
  is using webkit2gtk on GNU/Linux, which was really laggy when we were
  evaluating it.

## Licensing

All user-facing apps stored under `apps/` are licensed under General Public
License, version 3 or later. Refer to [this legal text](./apps/LICENSE) for
details, but the general requirements are 1) copyright and license notice must
be preserved, and 2) modifications must be under the same license.

All libraries stored under `crates/` are dual-licensed under MIT and Apache
License 2.0. Refer to [this legal text for MIT](./crates/LICENSE-MIT) and
[this legal text for Apache License 2.0](./crates/LICENSE-APACHE) for details,
but the general requirement is that copyright and license notice must be
preserved.
