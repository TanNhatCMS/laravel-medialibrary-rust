---
title: Installation and setup
weight: 4
---

- Install Rust 1.99+ and use `laravel-rust >=0.2.0, <1.0`.
- Add the crates.io dependency to your application:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = ">=0.2.0, <1.0", features = ["database-sqlite"] }
spatie-laravel-medialibrary = "0.2.0"
```

- The package enables Laravel's backend-neutral `database` feature. Select `database-sqlite`, `database-postgres` or `database-mysql` on your application's Laravel dependency; SQLite above is an example, not a package requirement.

- Image and Media Library use the same crates.io Image Optimizer dependency. No workspace-root patch is needed.

- Register `service_provider()` through `with_providers`. Package Tools registers media migrations, the library singleton, defaults, embedded browser assets and maintenance commands.
- Configure the application's database and named disks:

```rust
use laravel::{Application, config::{database::ConnectionConfig, filesystems::LocalDisk}};
use spatie_medialibrary::service_provider;

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.database.default = "primary".into();
        config.database.add_connection("primary", ConnectionConfig::new("sqlite://storage/app.sqlite?mode=rwc"));
        config.filesystems.add_disk("public", LocalDisk::new("storage/media").mount("/media").public());
    })
    .create();
```

- Run the application's `migrate --force` command before ingestion. The package creates `media` and `temporary_uploads`.
- Migrations ship in the crate and run alongside application migrations. The package build script watches the migration directory, including file additions, edits and renames; consuming applications do not copy package migrations.
- When the application owns the schema, register `service_provider().without_migrations()`. This skips all bundled migrations, including future additions, while keeping commands, assets and services. Auto-registration remains enabled by default.
- The application must supply any missing tables and columns. An existing PHP `media` table does not imply that `temporary_uploads` exists. Opting out does not validate or upgrade the schema; unlike PHP, Rust does not publish migration files into the application.
- Install the framework's `jobs` and `failed_jobs` migrations when using its database queue. See the [tested application migrations](https://github.com/spatie/laravel-medialibrary-rust/tree/main/tests/support/migrations).
- Call async I/O methods within an HTTP handler, console command, job or `app.scope(async || { ... }).await`:

```rust
let media = library.add_media_from_string(&your_model, "hello")
    .to_media_collection("documents", None).await?;
assert_eq!(library.download(&media, "").await?.bytes, b"hello");
```

- Resolve `MediaLibrary` from the application container for shared configuration. Set its `Config` section in `with_config`, or register a configured instance for custom strategies and definitions. HTTP handlers, workers and maintenance commands must use the same configuration.
- Defaults are the `public` disk, a 10 MiB input limit, queued conversions on `media`, and tiny responsive placeholders. Set `Config::conversions_disk` for a separate derivative disk.

## Environment

- The provider reads environment variables through the native `Env` parser. Invalid typed values fail application startup.

- `MEDIA_DISK` and optional `MEDIA_CONVERSIONS_DISK` select configured native disks.
- `MEDIA_MAX_FILE_SIZE` sets the input limit in bytes.
- `MEDIA_QUEUE_CONNECTION` selects a native queue connection, or uses the application's default when absent.
- `MEDIA_QUEUE` sets the queue name, defaulting to `media`.
- `QUEUE_CONVERSIONS_BY_DEFAULT` defaults to `true`. Explicit `queued()` and `non_queued()` definitions take precedence.
- `MEDIA_VERSION_URLS` defaults to `false`; `MEDIA_TINY_PLACEHOLDERS` defaults to `true`.

- Override environment defaults in application configuration:

```rust
use laravel::Application;

let app = Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        let mut media = config.section::<Config>().clone();
        media.queue_name = "images".into();
        media.queue_connection = Some("database".into());
        config.set(media);
    })
    .create();
```

- Configure strategies and definitions on a mutable library, then register it through `with_services`. Registration methods return `&mut Self`; fallible registrations return `Result<&mut Self>`:

```rust
library.path_generator(DefaultPathGenerator { prefix: "media".into() })
    .file_namer(DefaultFileNamer)
    .register_model(&article)?
    .register_collection(&your_model.kind, Collection::new("documents"));
```

- See [custom models](advanced-usage/using-your-own-model.md) and [custom jobs](advanced-usage/maintenance.md#custom-jobs) for replacement types.

## Setting up a queue

- Run `queue:work --queue=media` for serialized conversion and cleanup jobs.
- Immediate definitions run after the current transaction commits. Deferred scheduling is rejected. See [maintenance](advanced-usage/maintenance.md) and [delivery guarantees](storage-and-delivery.md).

<a id="existing-media-tables"></a>

## Existing media tables

- To share an existing PHP medialibrary v11 database and disk, select its column layout on the library:

```rust
use spatie_medialibrary::{MediaLibrary, PhpMediaRecord};

let mut library = MediaLibrary::new();
library.use_php_media_model::<PhpMediaRecord>()?;
```

- Register this instance in `with_services(|services| { services.instance(library); })` for HTTP requests, workers and maintenance commands. Register `service_provider().without_migrations()` to avoid running the snapshot-schema migration against an existing PHP table, and supply any required `temporary_uploads`, `jobs` and `failed_jobs` tables through application migrations. A PHP media table does not include them.
- `PhpMediaRecord` uses integer `model_id` values. Select `PhpStringMediaRecord` for tables created with `uuidMorphs` or string keys. Use the exact PHP morph alias or class name in `ModelRef::new`, or override `HasMedia::media_owner`. The owner type is not inferred from a Rust type name shared with PHP.
- Point identically named Laravel disks at the same roots or buckets. Originals use `{prefix}/{id}/{file_name}`, conversions use `{prefix}/{id}/conversions/{stem}-{conversion}.{extension}`, and responsive files use `{prefix}/{id}/responsive-images/{stem}___{conversion}_{width}_{height}.{extension}`. An empty prefix adds no directory. Original responsive metadata uses the key `media_library_original` on disk and `""` in Rust's media methods.
- Register the same conversion names, formats, `keep_original_format` settings and model-specific definitions as the PHP app. PHP's conversion flags do not store extensions. Unregistered conversions use PHP's default `jpg` extension; non-JPEG conversions need their definitions. Mirror custom PHP path generators and file namers with [path](advanced-usage/using-a-custom-directory-structure.md) and [naming](advanced-usage/naming-files.md) strategies.
- The adapter writes PHP's individual columns, boolean conversion flags and `urls`/`base64svg` responsive metadata. It does not require `data`, `revision`, `owner_kind` or a JSON-encoded owner ID. PHP arrays in empty JSON columns and nullable legacy UUID, MIME, conversion-disk, order and timestamp columns are accepted. New rows receive UUIDs and timestamps.
- Updates leave extra application columns untouched. Use [your own model](advanced-usage/using-your-own-model.md) for defaults, hooks, scopes or a custom table. PHP-layout updates use last-write-wins, not snapshot revisions. PHP paths are derived on read, so changing a path strategy changes where existing files are looked up. Coordinate writers when regenerating or renaming files.
- Existing PHP manipulations are preserved when saving or copying rows. Width, height, greyscale, blur, brightness, contrast, gamma and quarter-turn rotations can also be regenerated. Other stored operations return an explicit error on regeneration rather than silently changing the image. Rust-only manipulation enums that cannot be encoded as PHP operations are rejected on insertion; put these operations in your Rust conversion definition instead.
- PHP and Rust jobs have different payloads. Use separate worker queues; share media rows and files, not serialized jobs. Back up the database and disk before enabling a second writer.

<a id="setting-up-optimization-tools"></a>

## Optimization tools

- Install native optimizers separately, or use `non_optimized()` on a conversion.
- Install ImageMagick 7 for advanced filters and animated images, Poppler for PDFs, and FFmpeg for video. See [requirements](requirements.md).
