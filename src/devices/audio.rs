use pipewire::context::ContextBox;
use pipewire::loop_::Timeout;
use pipewire::main_loop::MainLoopBox;
use pipewire::properties::PropertiesBox;
use pipewire::registry::GlobalObject;
use pipewire::types::ObjectType;
use std::cell::RefCell;
use std::rc::Rc;

pub fn get_audio_sources() -> Vec<(u32, String, String)> {
    pipewire::init();

    let main_loop = MainLoopBox::new(None).expect("Failed to create PipeWire MainLoop");
    let context = ContextBox::new(main_loop.loop_(), Some(PropertiesBox::new()))
        .expect("Failed to create PipeWire context");
    let core = context.connect(None).expect("Failed to connect to PipeWire core");
    let registry = core.get_registry().expect("Failed to get PipeWire registry");

    let audio_sources = Rc::new(RefCell::new(Vec::new()));
    let audio_sources_clone = audio_sources.clone();

    let _listener = registry
        .add_listener_local()
        .global(
            move |global: &GlobalObject<_>| {
                if global.type_ != ObjectType::Node {
                    return;
                }
                let props = global.props;
                let media_class =
                    props.and_then(|p| p.get("media.class")).unwrap_or("");
                if media_class == "Audio/Source" || media_class == "Audio/Source/Virtual" {
                    let name = props.and_then(|p| p.get("node.name")).unwrap_or("Unknown");
                    let desc = props
                        .and_then(|p| p.get("node.description"))
                        .unwrap_or("No description");
                    audio_sources_clone
                        .borrow_mut()
                        .push((global.id, name.to_string(), desc.to_string()));
                }
            },
        )
        .register();

    main_loop.loop_().iterate(Timeout::None);
    let sources = audio_sources.borrow().clone();
    sources
}