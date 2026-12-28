//! One-output ext-session-lock client driven only by the compositor's inherited FD.
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    protocol::{wl_buffer, wl_compositor, wl_output, wl_registry, wl_shm, wl_shm_pool, wl_surface},
};
use wayland_protocols::ext::session_lock::v1::client::{
    ext_session_lock_manager_v1 as manager, ext_session_lock_surface_v1 as surface,
    ext_session_lock_v1 as lock,
};
#[derive(Default)]
pub(crate) struct Probe {
    pub(crate) locked: bool,
    pub(crate) error: Option<String>,
    manager: Option<manager::ExtSessionLockManagerV1>,
    sensitive_global: bool,
    fixture_output: bool,
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    output: Option<wl_output::WlOutput>,
    lock: Option<lock::ExtSessionLockV1>,
    surface: Option<wl_surface::WlSurface>,
    role: Option<surface::ExtSessionLockSurfaceV1>,
    buffer: Option<wl_buffer::WlBuffer>,
}
impl Probe {
    pub(crate) fn request_lock(
        &mut self,
        qh: &QueueHandle<Self>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.sensitive_global || !self.fixture_output {
            return Err(
                "Refused: not the restricted Baby Dragon protocol-test registry/output".into(),
            );
        }
        let manager = self
            .manager
            .as_ref()
            .ok_or("No dedicated experimental lock global")?;
        let compositor = self.compositor.as_ref().ok_or("No compositor")?;
        let output = self.output.as_ref().ok_or("No output")?;
        self.shm.as_ref().ok_or("No SHM")?;
        let lock = manager.lock(qh, ());
        let surface = compositor.create_surface(qh, ());
        self.role = Some(lock.get_lock_surface(&surface, output, qh, ()));
        self.surface = Some(surface);
        self.lock = Some(lock);
        Ok(())
    }
    pub(crate) fn unlock_test(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.locked {
            return Err("Cannot unlock before presentation acknowledgement".into());
        }
        self.lock.take().ok_or("No lock")?.unlock_and_destroy();
        if let Some(role) = self.role.take() {
            role.destroy();
        }
        if let Some(surface) = self.surface.take() {
            surface.destroy();
        }
        if let Some(buffer) = self.buffer.take() {
            buffer.destroy();
        }
        Ok(())
    }
}
impl Dispatch<wl_registry::WlRegistry, ()> for Probe {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "ext_session_lock_manager_v1" => {
                    state.manager = Some(registry.bind(name, 1, qh, ()))
                }
                "wl_compositor" => {
                    state.compositor = Some(registry.bind(name, version.min(4), qh, ()))
                }
                "wl_shm" => state.shm = Some(registry.bind(name, 1, qh, ())),
                "wl_data_device_manager"
                | "zwp_primary_selection_device_manager_v1"
                | "ext_foreign_toplevel_list_v1"
                | "zwlr_screencopy_manager_v1" => state.sensitive_global = true,
                "wl_output" if state.output.is_none() => {
                    state.output = Some(registry.bind(name, 1, qh, ()))
                }
                _ => {}
            }
        }
    }
}
delegate_noop!(Probe:ignore manager::ExtSessionLockManagerV1);
delegate_noop!(Probe:ignore wl_compositor::WlCompositor);
delegate_noop!(Probe:ignore wl_shm::WlShm);
delegate_noop!(Probe:ignore wl_shm_pool::WlShmPool);
impl Dispatch<wl_output::WlOutput, ()> for Probe {
    fn event(
        state: &mut Self,
        _: &wl_output::WlOutput,
        event: wl_output::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Geometry { make, model, .. } = event {
            state.fixture_output = make == "Baby Dragon" && model == "Nested display";
        }
    }
}
delegate_noop!(Probe:ignore wl_surface::WlSurface);
delegate_noop!(Probe:ignore wl_buffer::WlBuffer);
impl Dispatch<lock::ExtSessionLockV1, ()> for Probe {
    fn event(
        state: &mut Self,
        _: &lock::ExtSessionLockV1,
        event: lock::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            lock::Event::Locked => state.locked = true,
            lock::Event::Finished => state.error = Some("Lock refused".into()),
            _ => {}
        }
    }
}
impl Dispatch<surface::ExtSessionLockSurfaceV1, ()> for Probe {
    fn event(
        state: &mut Self,
        role: &surface::ExtSessionLockSurfaceV1,
        event: surface::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let surface::Event::Configure {
            serial,
            width,
            height,
        } = event
        {
            let Some(shm) = state.shm.as_ref() else {
                state.error = Some("No SHM".into());
                return;
            };
            let Some(surface) = state.surface.as_ref() else {
                state.error = Some("No surface".into());
                return;
            };
            match crate::buffer::fixture(shm, width, height, qh) {
                Ok(buffer) => {
                    role.ack_configure(serial);
                    surface.attach(Some(&buffer), 0, 0);
                    surface.damage(0, 0, width as i32, height as i32);
                    surface.commit();
                    if let Some(old) = state.buffer.replace(buffer) {
                        old.destroy();
                    }
                }
                Err(error) => state.error = Some(error.to_string()),
            }
        }
    }
}
