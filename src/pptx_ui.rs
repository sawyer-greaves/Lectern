//! Isolated, transparent frozen slide snapshots; original videos stay embedded.
use adw::{glib, prelude::*};
use std::time::Duration;
use webkit6::prelude::*;
pub async fn render(snapshot: lectern::export::Snapshot) -> Result<Vec<u8>, String> {
    let (plan, html, media) = adw::gio::spawn_blocking(move || {
        let plan = lectern::pptx::Plan::new(snapshot.deck())?;
        let media = snapshot.pptx_media(&plan.media_ids())?;
        Ok::<_, String>((plan, snapshot.html(true)?, media))
    })
    .await
    .map_err(|_| "PowerPoint preparation worker failed.")??;
    let renderer = crate::export_ui::Renderer::load(&html).await?;
    let args = glib::VariantDict::new(None);
    args.insert(
        "plan",
        serde_json::to_string(plan.layers()).map_err(|e| e.to_string())?,
    );
    let script = format!(
        "{}\nreturn await lecternPptxLayers(JSON.parse(plan));",
        include_str!("../assets/export/pptx.js")
    );
    renderer
        .view
        .call_async_javascript_function_future(&script, Some(&args.end()), None, None)
        .await
        .map_err(|e| format!("Cannot prepare PowerPoint layers: {e}"))?;
    let (w, h) = plan.raster_size();
    let scale = renderer.view.scale_factor().max(1) as u32;
    renderer
        .view
        .set_size_request((w / scale) as i32, (h / scale) as i32);
    let mut images = Vec::new();
    let mut total = 0;
    for index in 0..plan.layers().len() {
        let args = glib::VariantDict::new(None);
        args.insert("index", index as u32);
        args.insert("width", w / scale);
        args.insert("height", h / scale);
        renderer
            .view
            .call_async_javascript_function_future(
                "return await Promise.race([window.lecternPptxShow(index,width,height),new Promise((_,reject)=>setTimeout(()=>reject(Error('PowerPoint layer assets timed out')),30000))]);",
                Some(&args.end()),
                None,
                None,
            )
            .await
            .map_err(|e| format!("Cannot select PowerPoint layer: {e}"))?;
        let texture = glib::future_with_timeout(
            Duration::from_secs(30),
            renderer.view.snapshot_future(
                webkit6::SnapshotRegion::FullDocument,
                webkit6::SnapshotOptions::TRANSPARENT_BACKGROUND,
            ),
        )
        .await
        .map_err(|_| "PowerPoint image capture timed out.")?
        .map_err(|e| format!("Cannot capture PowerPoint layer: {e}"))?;
        if texture.width() <= 0
            || texture.height() <= 0
            || texture.width() as u64 * texture.height() as u64 > 64_000_000
        {
            return Err("PowerPoint image capture exceeds its size limit.".into());
        }
        let captured = texture.save_to_png_bytes();
        let bytes = if texture.width() == w as i32 && texture.height() == h as i32 {
            captured.to_vec()
        } else {
            let image =
                adw::gtk::gdk_pixbuf::Pixbuf::from_read(std::io::Cursor::new(captured.to_vec()))
                    .map_err(|e| e.to_string())?;
            image
                .scale_simple(
                    w as i32,
                    h as i32,
                    adw::gtk::gdk_pixbuf::InterpType::Bilinear,
                )
                .ok_or("Cannot resize PowerPoint image.")?
                .save_to_bufferv("png", &[])
                .map_err(|e| e.to_string())?
        };
        total += bytes.len();
        if total > 128 * 1024 * 1024 {
            return Err("PowerPoint images exceed 128 MiB. Split the presentation.".into());
        }
        images.push(bytes);
    }
    if !renderer.embedded_only() {
        return Err("PowerPoint export requested an external resource.".into());
    }
    adw::gio::spawn_blocking(move || plan.package(images, media))
        .await
        .map_err(|_| "PowerPoint packaging worker failed.")?
}
