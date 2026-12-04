# Changelog

All notable changes to `spatie-laravel-medialibrary` will be documented in this file.

## Unreleased

## 0.2.0

- Require `laravel-rust >=0.2.0`. Declare embedded migrations with the module-level `migrations!(fn ...)` macro that framework 0.2 requires.

## 0.1.4

- Share existing PHP medialibrary v11 tables and storage through overridable PHP-column models and repositories, including integer/string morph keys and nullable legacy fields.
- Read and write PHP original/conversion paths, boolean conversion flags, responsive filenames and SVG placeholders, nested custom properties and persisted manipulation overrides. Preserve extra application columns and unsupported stored manipulations.
- Add opt-in `s3` support for public-read object ACLs on selected disks, including originals, conversions, responsive images and renamed files.
- Exercise the actual PHP package and Rust against the same database/files in Linux CI, and verify anonymous public/private access against an S3 emulator.

## 0.1.3

- Add `service_provider().without_migrations()` through Package Tools 0.1.5. Keep commands, assets and services while leaving all bundled schema changes to the application; auto-registration remains enabled by default.
- Document existing schemas and missing auxiliary tables such as `temporary_uploads`. Thanks to MElkmeshi for reporting the collision and contributing the regression scenario in #20.

## 0.1.2

- Serve embedded browser assets through Laravel's native asset routing, with hash-versioned URLs and application overrides in `public/vendor/media-library/`.
- Export upload and discard handlers for application-owned routes and handler-based URL generation.

## 0.1.1

- Stream URL ingestion through a reusable Laravel HTTP client, with native HTTP fakes and tracing, bounded temporary-file storage and a total download timeout.
- Add an async `Downloader::fetch` override while retaining synchronous custom downloaders and stream overrides. Construct the built-in downloader with `HttpDownloader::default()`.
- Let applications select their database backend instead of forcing SQLite.
- Rebuild embedded migrations when migration files are added, changed or renamed.

## 0.1.0

- Add session-bound temporary uploads, replaceable native upload models, validation, attach/sync, pruning and browser upload/collection components.
- Correct Crop and Max resizing, add FillMax, and match fit rounding and canvas positioning in both image processors.
- Preserve public media UUIDs when moving files, including during temporary-upload attachment.
- Rename the Cargo package while keeping the `spatie_medialibrary` library name.
- Register package resources through `service_provider()` and package tools.
- Initial development: media collections, file storage, image conversions, responsive images, downloads and maintenance commands.
