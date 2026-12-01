use gtk4::{Box as GtkBox, Orientation};
use gtk4::prelude::*;
use gstreamer as gst;
use gstreamer::glib::object::{Cast as _, ObjectExt as _};
use gstreamer::prelude::*;

pub fn build_preview() -> GtkBox {
    gst::init().unwrap();

    let container = GtkBox::new(Orientation::Vertical, 5);
    let preview_box = GtkBox::new(Orientation::Vertical, 0);
    container.append(&preview_box);

    let pipeline_str = "pipewiresrc ! videoconvert ! queue ! gtksink name=sink";
    let pipeline = gst::parse::launch(pipeline_str).expect("Failed to create preview pipeline");
    let pipeline = pipeline.downcast::<gst::Pipeline>().unwrap();

    let sink = pipeline.by_name("sink").expect("Failed to find gtksink");
    // gtksink's "widget" property is a GtkWidget*. gtk4 and gstreamer in this
    // project are built against two different (major-incompatible) glib
    // versions, so the value cannot be read as `gtk4::Widget` directly: pull
    // out the raw GObject and re-wrap it on the gtk side instead.
    if let Ok(Some(obj)) = sink.property_value("widget").get::<Option<gst::glib::Object>>() {
        let raw: *mut gtk4::ffi::GtkWidget = gst::glib::translate::ToGlibPtr::<
            '_,
            *mut gst::glib::gobject_ffi::GObject,
        >::to_glib_none(&obj)
        .0 as *mut _;
        let sink_widget: gtk4::Widget =
            unsafe { gtk4::glib::translate::from_glib_none(raw) };
        preview_box.append(&sink_widget);
        sink_widget.set_size_request(1280, 720);
    }

    pipeline.set_state(gst::State::Playing).unwrap();

    container
}
