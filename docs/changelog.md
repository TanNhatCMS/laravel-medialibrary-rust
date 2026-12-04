---
title: Changelog
weight: 6
---

- Version 0.2.0 requires `laravel-rust >=0.2.0` and declares embedded migrations with the module-level `migrations!(fn ...)` macro. See [upgrading](upgrading.md).
- Version 0.1.4 shares existing PHP v11 media tables and files through overridable models and repositories, and adds opt-in public S3 upload visibility. See [existing media tables](installation-setup.md#existing-media-tables) for setup.
- Version 0.1.2 registers embedded browser assets with Laravel's native asset routing and application overrides. Upload and discard handlers are public for application-owned routes and URL generation.
- Version 0.1.1 adds native fakeable streaming URL ingestion and async downloader overrides, leaves database driver selection to the application, and watches embedded migrations for rebuilds. It includes API changes under the patch-only release policy. See [upgrading](upgrading.md) for the changed downloader constructor and database features.
- Version 0.1 includes media collections, storage, conversions, responsive images, downloads, temporary uploads and maintenance commands.
- See the [changelog on GitHub](https://github.com/spatie/laravel-medialibrary-rust/blob/main/CHANGELOG.md).
