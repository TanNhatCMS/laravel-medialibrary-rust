#![allow(dead_code)]

use image::{ImageFormat, Rgb, RgbImage};
use laravel::{
    Application,
    config::{database::ConnectionConfig, filesystems::LocalDisk},
    container::Inject,
    event::Event,
    model::{Hooks, model},
    testing::MakesConsoleRequests,
};
use spatie_medialibrary::{
    Collection, Conversion, HasMedia, Media, MediaEvent, MediaLibrary, service_provider,
};
use std::{
    io::Cursor,
    path::Path,
    sync::{Arc, Mutex},
};

#[model(table = "articles", hooks)]
pub struct Article {
    pub id: i64,
    pub title: String,
}

impl HasMedia for Article {
    fn media_collections(&self) -> Vec<Collection> {
        vec![Collection::new("photos").accepts_mime_types(["image/png"])]
    }
    fn media_conversions(&self, media: Option<&Media>) -> Vec<Conversion> {
        let width = media
            .and_then(|media| media.get_custom_property("width"))
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(30) as u32;
        vec![
            Conversion::new("thumb")
                .width(width)
                .non_queued()
                .non_optimized(),
        ]
    }
}

impl Hooks for Article {
    async fn deleting(&self) -> laravel::Result<()> {
        laravel::resolve::<MediaLibrary>()
            .await?
            .delete_owner(&self.media_owner()?, false)
            .await?;
        Ok(())
    }
}

pub type Events = Arc<Mutex<Vec<(String, i64)>>>;

pub fn application(root: &Path) -> Application {
    application_with(root, MediaLibrary::new(), Events::default())
}

laravel::db::migrations!(pub fn migrations = "tests/support/migrations");

pub fn application_with(root: &Path, library: MediaLibrary, events: Events) -> Application {
    let root = root.to_owned();
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(move |config, _| {
            let path = root.join("database.sqlite");
            let mut connection =
                ConnectionConfig::new(format!("sqlite://{}?mode=rwc", path.display()));
            connection.max_connections = 1;
            config.database.default = "primary".into();
            config.database.add_connection("primary", connection);
            config.filesystems.add_disk(
                "public",
                LocalDisk::new(root.join("originals"))
                    .mount("/media")
                    .public(),
            );
            config.filesystems.add_disk(
                "conversions",
                LocalDisk::new(root.join("derivatives"))
                    .mount("/derivatives")
                    .public(),
            );
            config.queue.default = "database".into();
        })
        .with_services(move |services| {
            services.instance(library);
            services.instance(events);
            services.migrations().add(migrations());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/download", |library: Inject<MediaLibrary>| async move {
                    let media = library.find(1).await?;
                    Ok::<_, laravel::Error>(library.response(&media, "", false)?)
                });
                route.get("/archive", |library: Inject<MediaLibrary>| async move {
                    let media = library.find(1).await?;
                    Ok::<_, laravel::Error>(
                        library
                            .zip_response(
                                &[media],
                                "files.zip",
                                zip::write::SimpleFileOptions::default(),
                            )
                            .await?,
                    )
                });
            });
        })
        .with_events(|events, _| {
            events.listen(
                |event: Event<MediaEvent>, seen: Inject<Events>| async move {
                    seen.lock()
                        .unwrap()
                        .push((event.name.clone(), event.media.id));
                },
            );
        })
        .create()
}

pub async fn migrate(app: &Application) {
    app.command("migrate --force").await.assert_successful();
}

pub async fn work(app: &Application) {
    app.command("queue:work --stop-when-empty --queue=media --sleep=0")
        .await
        .assert_successful();
}

pub fn image() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_fn(96, 32, |x, y| Rgb([x as u8, y as u8, 180]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}
