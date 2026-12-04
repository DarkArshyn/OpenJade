//! Single-frame Vulkan presentation with an original diagnostic textured panel.
#[path = "frame_timing.rs"]
mod frame_timing;
#[path = "panel.rs"]
mod panel;
use ash::{vk, Entry};
use jade_assets::Scene;
use panel::{AnimationFrame, Panel};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::{
    ffi::CStr,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};
use winit::window::Window;

static ERRORS: AtomicUsize = AtomicUsize::new(0);
pub fn validation_errors() -> usize {
    ERRORS.load(Ordering::Relaxed)
}

unsafe extern "system" fn debug(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _: *mut std::ffi::c_void,
) -> vk::Bool32 {
    if severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR) {
        ERRORS.fetch_add(1, Ordering::Relaxed);
    }
    if !data.is_null() && !(*data).p_message.is_null() {
        eprintln!(
            "Vulkan {severity:?}: {}",
            CStr::from_ptr((*data).p_message).to_string_lossy()
        );
    }
    vk::FALSE
}

pub struct Presenter {
    // The window and loader outlive every Vulkan child, including on init failure.
    pub window: Arc<Window>,
    _entry: Entry,
    instance: ash::Instance,
    debug_loader: ash::ext::debug_utils::Instance,
    messenger: vk::DebugUtilsMessengerEXT,
    surface_loader: ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical: vk::PhysicalDevice,
    device: Option<ash::Device>,
    queue: vk::Queue,
    swap_loader: Option<ash::khr::swapchain::Device>,
    swap: vk::SwapchainKHR,
    images: Vec<vk::Image>,
    done: Vec<vk::Semaphore>,
    acquired: vk::Semaphore,
    fence: vk::Fence,
    pool: vk::CommandPool,
    command: vk::CommandBuffer,
    dirty: bool,
    panel: Option<Panel>,
    scene: Option<Scene>,
    fixed_seconds: Option<f32>,
    generated_light: jade_assets::actor::GeneratedLight,
    material_clock: std::time::Instant,
    palm_frame: Option<std::time::Instant>,
    menu_frame: Option<([f32; 20], Option<u32>)>,
    idle_capture_start: Option<f64>,
    gamma: Option<u8>,
    native_ui: Vec<f32>,
    native_opacities: Vec<f32>,
    vsync: bool,
    timing: frame_timing::Timing,
    queries: vk::QueryPool,
    query_pending: bool,
    timestamp_period: f32,
    timestamp_bits: u32,
}

impl Presenter {
    pub fn new(
        window: Arc<Window>,
        validation: bool,
        scene: Option<Scene>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let timing = frame_timing::Timing::new()?;
        let fixed_seconds = std::env::var("OPENJADE_CAPTURE_SECONDS")
            .ok()
            .map(|s| s.parse::<f32>())
            .transpose()?;
        if fixed_seconds.is_some_and(|t| !t.is_finite() || !(0.0..=86400.0).contains(&t)) {
            return Err("Invalid OPENJADE_CAPTURE_SECONDS".into());
        }
        let generated_light = match std::env::var("OPENJADE_GENERATED_LIGHT").as_deref() {
            Err(std::env::VarError::NotPresent) | Ok("dynamic") => {
                jade_assets::actor::GeneratedLight::Dynamic
            }
            Ok("frozen") => jade_assets::actor::GeneratedLight::Frozen,
            Ok("off") => jade_assets::actor::GeneratedLight::Disabled,
            _ => {
                return Err(
                    "Invalid OPENJADE_GENERATED_LIGHT; expected dynamic, frozen or off".into(),
                )
            }
        };
        if std::env::var_os("OPENJADE_GENERATED_LIGHT").is_some() {
            println!("Generated light diagnostic: {generated_light:?}");
        }
        // SAFETY: retained Arc keeps native handles alive. Each created handle is
        // immediately owned by Presenter and released in reverse dependency order.
        unsafe {
            let entry = Entry::load()?;
            let display = window.display_handle()?.as_raw();
            let handle = window.window_handle()?.as_raw();
            let mut extensions = ash_window::enumerate_required_extensions(display)?.to_vec();
            let layers = if validation {
                let available = entry.enumerate_instance_layer_properties()?;
                if !available.iter().any(|p| {
                    CStr::from_ptr(p.layer_name.as_ptr()) == c"VK_LAYER_KHRONOS_validation"
                }) {
                    return Err("Validation layer missing".into());
                }
                extensions.push(ash::ext::debug_utils::NAME.as_ptr());
                vec![c"VK_LAYER_KHRONOS_validation".as_ptr()]
            } else {
                vec![]
            };
            let app = vk::ApplicationInfo::default()
                .application_name(c"OpenJade")
                .api_version(vk::API_VERSION_1_0);
            let instance = entry.create_instance(
                &vk::InstanceCreateInfo::default()
                    .application_info(&app)
                    .enabled_extension_names(&extensions)
                    .enabled_layer_names(&layers),
                None,
            )?;
            let mut this = Self {
                fixed_seconds,
                generated_light,
                material_clock: std::time::Instant::now(),
                palm_frame: None,
                debug_loader: ash::ext::debug_utils::Instance::new(&entry, &instance),
                surface_loader: ash::khr::surface::Instance::new(&entry, &instance),
                window,
                _entry: entry,
                instance,
                messenger: vk::DebugUtilsMessengerEXT::null(),
                surface: vk::SurfaceKHR::null(),
                physical: vk::PhysicalDevice::null(),
                device: None,
                queue: vk::Queue::null(),
                swap_loader: None,
                swap: vk::SwapchainKHR::null(),
                images: vec![],
                done: vec![],
                acquired: vk::Semaphore::null(),
                fence: vk::Fence::null(),
                pool: vk::CommandPool::null(),
                command: vk::CommandBuffer::null(),
                dirty: true,
                panel: None,
                scene,
                menu_frame: None,
                idle_capture_start: std::env::var("OPENJADE_PRINCE_IDLE_START")
                    .ok()
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|s| s.is_finite() && (0. ..=86400.).contains(s)),
                gamma: None,
                native_ui: Vec::new(),
                native_opacities: Vec::new(),
                vsync: true,
                timing,
                queries: vk::QueryPool::null(),
                query_pending: false,
                timestamp_period: 0.,
                timestamp_bits: 0,
            };
            if validation {
                this.messenger = this.debug_loader.create_debug_utils_messenger(
                    &vk::DebugUtilsMessengerCreateInfoEXT::default()
                        .message_severity(
                            vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                                | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
                        )
                        .message_type(
                            vk::DebugUtilsMessageTypeFlagsEXT::GENERAL
                                | vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                                | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
                        )
                        .pfn_user_callback(Some(debug)),
                    None,
                )?;
            }
            this.surface =
                ash_window::create_surface(&this._entry, &this.instance, display, handle, None)?;
            let mut selected = None;
            for gpu in this.instance.enumerate_physical_devices()? {
                let ext = this.instance.enumerate_device_extension_properties(gpu)?;
                if !ext
                    .iter()
                    .any(|e| CStr::from_ptr(e.extension_name.as_ptr()) == ash::khr::swapchain::NAME)
                {
                    continue;
                }
                for (i, q) in this
                    .instance
                    .get_physical_device_queue_family_properties(gpu)
                    .iter()
                    .enumerate()
                {
                    if q.queue_count > 0
                        && q.queue_flags.contains(vk::QueueFlags::GRAPHICS)
                        && this.surface_loader.get_physical_device_surface_support(
                            gpu,
                            i as u32,
                            this.surface,
                        )?
                    {
                        selected = Some((gpu, i as u32));
                        break;
                    }
                }
                if selected.is_some() {
                    break;
                }
            }
            let (gpu, family) =
                selected.ok_or("No graphics/present queue with swapchain support")?;
            this.physical = gpu;
            let priorities = [1.0];
            let queues = [vk::DeviceQueueCreateInfo::default()
                .queue_family_index(family)
                .queue_priorities(&priorities)];
            let ext = [ash::khr::swapchain::NAME.as_ptr()];
            let device = this.instance.create_device(
                gpu,
                &vk::DeviceCreateInfo::default()
                    .queue_create_infos(&queues)
                    .enabled_extension_names(&ext),
                None,
            )?;
            this.queue = device.get_device_queue(family, 0);
            this.swap_loader = Some(ash::khr::swapchain::Device::new(&this.instance, &device));
            this.device = Some(device);
            let d = this.device.as_ref().unwrap();
            this.pool = d.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?;
            this.command = d.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(this.pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )?[0];
            this.acquired = d.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?;
            this.fence = d.create_fence(
                &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                None,
            )?;
            let p = this.instance.get_physical_device_properties(gpu);
            if this.timing.enabled() {
                this.timestamp_bits = this
                    .instance
                    .get_physical_device_queue_family_properties(gpu)[family as usize]
                    .timestamp_valid_bits;
                this.timestamp_period = p.limits.timestamp_period;
                if this.timestamp_bits > 0 {
                    this.queries = d.create_query_pool(
                        &vk::QueryPoolCreateInfo::default()
                            .query_type(vk::QueryType::TIMESTAMP)
                            .query_count(2),
                        None,
                    )?;
                }
            }
            println!(
                "Present adapter: {}",
                CStr::from_ptr(p.device_name.as_ptr()).to_string_lossy()
            );
            if let Some(vsync) = this.timing.vsync {
                if !this.set_vsync(vsync)? {
                    return Err("Requested profile present mode unavailable".into());
                }
            }
            Ok(this)
        }
    }
    pub fn profile_complete(&self) -> bool {
        self.timing.complete()
    }
    pub fn native_ui(&mut self, vertices: &[f32], opacities: &[f32]) {
        self.native_opacities.clear();
        self.native_opacities.extend_from_slice(opacities);
        self.native_ui.clear();
        self.native_ui.extend_from_slice(vertices);
    }
    pub fn set_filter(&mut self, filter: jade_assets::TextureFilter) {
        if let Some(scene) = &mut self.scene {
            if scene.filter != filter {
                scene.filter = filter;
                self.dirty = true;
            }
        }
    }
    pub fn set_vsync(&mut self, enabled: bool) -> Result<bool, vk::Result> {
        let enabled = self.timing.vsync.unwrap_or(enabled);
        if !enabled {
            let modes = unsafe {
                self.surface_loader
                    .get_physical_device_surface_present_modes(self.physical, self.surface)?
            };
            if !modes.contains(&vk::PresentModeKHR::IMMEDIATE) {
                return Ok(false);
            }
        }
        if self.vsync != enabled {
            self.vsync = enabled;
            self.dirty = true;
        }
        Ok(true)
    }
    pub fn set_gamma(&mut self, value: Option<u8>) {
        self.gamma = value;
    }
    pub fn has_prince_step(&self) -> bool {
        self.scene
            .as_ref()
            .and_then(|s| s.actor.as_ref())
            .is_some_and(|a| a.has_step())
    }
    pub fn prince_step(&self, direction: [f32; 2], enabled: bool, dt: f64, camera: [f32; 13]) {
        if let Some(actor) = self.scene.as_ref().and_then(|s| s.actor.as_ref()) {
            let right = [camera[3], camera[4]];
            let forward = [camera[9], camera[10]];
            let norm = |v: [f32; 2]| {
                let n = v[0].hypot(v[1]);
                if n > 1e-6 {
                    v.map(|x| x / n)
                } else {
                    [0.; 2]
                }
            };
            let right = norm(right);
            let forward = norm(forward);
            actor.advance_step_world(
                std::array::from_fn(|i| right[i] * direction[0] + forward[i] * direction[1]),
                enabled,
                dt,
            );
        }
    }
    pub fn prince_camera_state(&self, completed: bool) {
        if let Some(actor) = self.scene.as_ref().and_then(|s| s.actor.as_ref()) {
            let seconds = self
                .fixed_seconds
                .map(f64::from)
                .unwrap_or_else(|| self.material_clock.elapsed().as_secs_f64());
            actor.set_idle_active(completed, seconds);
        }
    }
    pub fn menu_frame(&mut self, camera: [f32; 13], vertex: Option<u32>) {
        let mut constants = [0.; 20];
        for i in 0..4 {
            constants[i * 4..i * 4 + 3].copy_from_slice(&camera[i * 3..i * 3 + 3]);
        }
        constants[16] = 1. / (camera[12].to_radians() * 0.5).tan();
        constants[17] = 4. / 3.;
        constants[18] = 0.1;
        constants[19] = 1000.;
        self.menu_frame = Some((constants, vertex));
    }
    pub fn resize(&mut self) {
        self.dirty = true;
    }
    unsafe fn recreate(&mut self) -> Result<(), vk::Result> {
        let d = self.device.as_ref().unwrap();
        d.device_wait_idle()?;
        self.panel.take();
        for s in self.done.drain(..) {
            d.destroy_semaphore(s, None);
        }
        let loader = self.swap_loader.as_ref().unwrap();
        if self.swap != vk::SwapchainKHR::null() {
            loader.destroy_swapchain(self.swap, None);
            self.swap = vk::SwapchainKHR::null();
        }
        let caps = self
            .surface_loader
            .get_physical_device_surface_capabilities(self.physical, self.surface)?;
        if !caps
            .supported_usage_flags
            .contains(vk::ImageUsageFlags::COLOR_ATTACHMENT)
        {
            return Err(vk::Result::ERROR_FORMAT_NOT_SUPPORTED);
        }
        let formats = self
            .surface_loader
            .get_physical_device_surface_formats(self.physical, self.surface)?;
        let srgb = self
            .scene
            .as_ref()
            .is_none_or(|s| s.color_pipeline == jade_assets::ColorPipeline::Srgb);
        let format =
            select_color_format(&formats, srgb).ok_or(vk::Result::ERROR_FORMAT_NOT_SUPPORTED)?;
        println!(
            "Presentation: {:?} / {:?}",
            format.format, format.color_space
        );
        let size = self.window.inner_size();
        let extent = if caps.current_extent.width != u32::MAX {
            caps.current_extent
        } else {
            vk::Extent2D {
                width: size
                    .width
                    .clamp(caps.min_image_extent.width, caps.max_image_extent.width),
                height: size
                    .height
                    .clamp(caps.min_image_extent.height, caps.max_image_extent.height),
            }
        };
        let count = if caps.max_image_count == 0 {
            caps.min_image_count + 1
        } else {
            (caps.min_image_count + 1).min(caps.max_image_count)
        };
        let alpha = [
            vk::CompositeAlphaFlagsKHR::OPAQUE,
            vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
            vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
            vk::CompositeAlphaFlagsKHR::INHERIT,
        ]
        .into_iter()
        .find(|a| caps.supported_composite_alpha.contains(*a))
        .ok_or(vk::Result::ERROR_FORMAT_NOT_SUPPORTED)?;
        self.swap = loader.create_swapchain(
            &vk::SwapchainCreateInfoKHR::default()
                .surface(self.surface)
                .min_image_count(count)
                .image_format(format.format)
                .image_color_space(format.color_space)
                .image_extent(extent)
                .image_array_layers(1)
                .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
                .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
                .pre_transform(caps.current_transform)
                .composite_alpha(alpha)
                .present_mode(if self.vsync {
                    vk::PresentModeKHR::FIFO
                } else {
                    vk::PresentModeKHR::IMMEDIATE
                })
                .clipped(true),
            None,
        )?;
        self.images = loader.get_swapchain_images(self.swap)?;
        for _ in &self.images {
            self.done
                .push(d.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?);
        }
        println!(
            "Present mode: {:?}",
            if self.vsync {
                vk::PresentModeKHR::FIFO
            } else {
                vk::PresentModeKHR::IMMEDIATE
            }
        );
        println!(
            "Swapchain {}x{}; {} images",
            extent.width,
            extent.height,
            self.images.len()
        );
        self.panel = Some(Panel::new(
            d,
            &self.instance,
            self.physical,
            &self.images,
            format.format,
            extent,
            self.command,
            self.queue,
            self.scene.as_ref(),
        )?);
        self.dirty = false;
        Ok(())
    }
    pub fn draw(&mut self) -> Result<bool, vk::Result> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(false);
        }
        // SAFETY: one frame in flight. Fence protects command reuse; acquire waits
        // at COLOR_ATTACHMENT_OUTPUT. Render-finished semaphores are allocated per swapchain image.
        unsafe {
            let started = std::time::Instant::now();
            let rebuilt = self.dirty;
            if self.dirty {
                self.recreate()?;
            }
            // These owned CPU results do not access mapped GPU resources. Evaluate them
            // while the previous submission/presentation may still be in flight.
            let now = std::time::Instant::now();
            let actor_seconds = self
                .fixed_seconds
                .map(f64::from)
                .unwrap_or_else(|| self.material_clock.elapsed().as_secs_f64());
            if let (Some(start), Some(actor)) = (
                self.idle_capture_start,
                self.scene.as_ref().and_then(|s| s.actor.as_ref()),
            ) {
                actor.set_idle_active(actor_seconds >= start, start);
            }
            let actor_positions = self
                .scene
                .as_ref()
                .and_then(|s| s.actor.as_ref())
                .map(|a| {
                    let camera = self
                        .menu_frame
                        .map(|(camera, _)| [camera[0], camera[1], camera[2]])
                        .unwrap_or_else(|| {
                            self.scene.as_ref().unwrap().camera[..3].try_into().unwrap()
                        });
                    a.render_vertices_for_camera(actor_seconds, camera, self.generated_light)
                })
                .unwrap_or_default();
            let reflection_uvs = self
                .scene
                .as_ref()
                .and_then(|s| {
                    let r = s.reflection?;
                    let actor = s.actor.as_ref()?;
                    let (right, up) = self
                        .menu_frame
                        .map(|(c, _)| (c[4..7].try_into().unwrap(), c[8..11].try_into().unwrap()))
                        .unwrap_or((
                            s.camera[3..6].try_into().unwrap(),
                            s.camera[6..9].try_into().unwrap(),
                        ));
                    Some(actor.reflection_uvs(actor_seconds, r.first, r.count, right, up))
                })
                .unwrap_or_default();
            let (palms, curtain, mut rain, mut splash, mut birds, mut pollen, mut fog, mut flight) =
                self.scene.as_mut().map_or(
                    (&mut [][..], &mut [][..], None, None, None, None, None, None),
                    |s| {
                        (
                            s.palms.as_mut_slice(),
                            s.curtains.as_mut_slice(),
                            s.rain.as_mut(),
                            s.splashes.as_mut(),
                            s.birds.as_mut(),
                            s.pollen.as_mut(),
                            s.fog.as_mut(),
                            s.flight.as_mut(),
                        )
                    },
                );
            let last = self.palm_frame.replace(now);
            let step = match self.fixed_seconds {
                Some(t) => last.is_none().then_some(t),
                None => last.map(|at| (now - at).as_secs_f32().clamp(0.001, 0.1)),
            };
            if let Some(dt) = step {
                for vertex in palms.iter_mut() {
                    vertex.advance(dt);
                }
            }
            if let Some(dt) = step {
                for cloth in curtain.iter_mut() {
                    cloth.advance(dt);
                }
            }
            if let (Some(dt), Some(rain)) = (step, rain.as_deref_mut()) {
                rain.advance(dt);
            }
            for (particles, live_clock) in [
                (splash.as_deref_mut(), false),
                (birds.as_deref_mut(), false),
                (pollen.as_deref_mut(), self.fixed_seconds.is_none()),
                (fog.as_deref_mut(), self.fixed_seconds.is_none()),
            ]
            .into_iter()
            .filter_map(|(particles, live)| particles.map(|p| (p, live)))
            {
                if let Some((camera, _)) = self.menu_frame {
                    particles.billboard = [
                        camera[4..7].try_into().unwrap(),
                        std::array::from_fn(|i| -camera[8 + i]),
                    ];
                }
                if live_clock {
                    particles.advance_frame(step.unwrap_or(0.));
                } else {
                    particles.advance(step.unwrap_or(0.));
                }
            }
            if let (Some(dt), Some(flight)) = (step, flight.as_deref_mut()) {
                flight.advance(dt);
            }
            let simulated_at = std::time::Instant::now();
            let d = self.device.as_ref().unwrap();
            let loader = self.swap_loader.as_ref().unwrap();
            d.wait_for_fences(&[self.fence], true, u64::MAX)?;
            let fence_done = std::time::Instant::now();
            if self.query_pending {
                let mut ticks = [0u64; 2];
                d.get_query_pool_results(
                    self.queries,
                    0,
                    &mut ticks,
                    vk::QueryResultFlags::TYPE_64,
                )?;
                self.timing.gpu(frame_timing::gpu_ms(
                    ticks,
                    self.timestamp_bits,
                    self.timestamp_period,
                ));
                self.query_pending = false;
            }
            let (index, suboptimal) = match loader.acquire_next_image(
                self.swap,
                u64::MAX,
                self.acquired,
                vk::Fence::null(),
            ) {
                Ok(v) => v,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                    self.dirty = true;
                    return Ok(false);
                }
                Err(e) => return Err(e),
            };
            let acquired_at = std::time::Instant::now();
            d.reset_command_buffer(self.command, vk::CommandBufferResetFlags::empty())?;
            d.begin_command_buffer(self.command, &vk::CommandBufferBeginInfo::default())?;
            if self.queries != vk::QueryPool::null() {
                d.cmd_reset_query_pool(self.command, self.queries, 0, 2);
                d.cmd_write_timestamp(
                    self.command,
                    vk::PipelineStageFlags::TOP_OF_PIPE,
                    self.queries,
                    0,
                );
            }
            self.panel.as_ref().unwrap().draw(
                self.command,
                index as usize,
                self.menu_frame,
                self.gamma,
                (&self.native_ui, &self.native_opacities),
                AnimationFrame {
                    actor: &actor_positions,
                    reflection_uvs: &reflection_uvs,
                    elapsed: self
                        .fixed_seconds
                        .map(f64::from)
                        .unwrap_or_else(|| self.material_clock.elapsed().as_secs_f64()),
                    palms,
                    curtain,
                    rain: [
                        rain.as_deref(),
                        splash.as_deref(),
                        birds.as_deref(),
                        pollen.as_deref(),
                        fog.as_deref(),
                    ],
                    flight: flight.as_deref(),
                },
            )?;
            if self.queries != vk::QueryPool::null() {
                d.cmd_write_timestamp(
                    self.command,
                    vk::PipelineStageFlags::BOTTOM_OF_PIPE,
                    self.queries,
                    1,
                );
            }
            d.end_command_buffer(self.command)?;
            let recorded_at = std::time::Instant::now();
            let wait = [self.acquired];
            // Profiling waits before its first timestamp so acquire latency is not GPU work.
            let stage = [if self.timing.enabled() {
                vk::PipelineStageFlags::TOP_OF_PIPE
            } else {
                vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT
            }];
            let cmd = [self.command];
            let signal = [self.done[index as usize]];
            d.reset_fences(&[self.fence])?;
            d.queue_submit(
                self.queue,
                &[vk::SubmitInfo::default()
                    .wait_semaphores(&wait)
                    .wait_dst_stage_mask(&stage)
                    .command_buffers(&cmd)
                    .signal_semaphores(&signal)],
                self.fence,
            )?;
            self.query_pending = self.queries != vk::QueryPool::null();
            let submitted_at = std::time::Instant::now();
            let swaps = [self.swap];
            let indices = [index];
            match loader.queue_present(
                self.queue,
                &vk::PresentInfoKHR::default()
                    .wait_semaphores(&signal)
                    .swapchains(&swaps)
                    .image_indices(&indices),
            ) {
                Ok(s) => self.dirty |= s || suboptimal,
                Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.dirty = true,
                Err(e) => return Err(e),
            }
            self.timing.frame(
                [
                    started,
                    simulated_at,
                    fence_done,
                    acquired_at,
                    recorded_at,
                    submitted_at,
                    std::time::Instant::now(),
                ],
                rebuilt,
            );
            Ok(true)
        }
    }
}
impl Drop for Presenter {
    fn drop(&mut self) {
        // SAFETY: idle before freeing GPU resources; null handles are permitted.
        unsafe {
            if let Some(d) = &self.device {
                let _ = d.device_wait_idle();
                self.timing.report();
                if self.queries != vk::QueryPool::null() {
                    d.destroy_query_pool(self.queries, None);
                }
                self.panel.take();
                for s in self.done.drain(..) {
                    d.destroy_semaphore(s, None);
                }
                d.destroy_fence(self.fence, None);
                d.destroy_semaphore(self.acquired, None);
                d.destroy_command_pool(self.pool, None);
                if let Some(l) = &self.swap_loader {
                    l.destroy_swapchain(self.swap, None);
                }
                d.destroy_device(None);
            }
            self.surface_loader.destroy_surface(self.surface, None);
            if self.messenger != vk::DebugUtilsMessengerEXT::null() {
                self.debug_loader
                    .destroy_debug_utils_messenger(self.messenger, None);
            }
            self.instance.destroy_instance(None);
        }
    }
}

// Never silently switch transfer functions or choose an HDR surface.
fn select_color_format(
    formats: &[vk::SurfaceFormatKHR],
    srgb: bool,
) -> Option<vk::SurfaceFormatKHR> {
    let preferred = if srgb {
        [vk::Format::B8G8R8A8_SRGB, vk::Format::R8G8B8A8_SRGB]
    } else {
        [vk::Format::B8G8R8A8_UNORM, vk::Format::R8G8B8A8_UNORM]
    };
    for wanted in preferred {
        if let Some(f) = formats
            .iter()
            .find(|f| f.format == wanted && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR)
        {
            return Some(*f);
        }
    }
    formats
        .iter()
        .find(|f| {
            f.format == vk::Format::UNDEFINED && f.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        })
        .map(|f| vk::SurfaceFormatKHR {
            format: preferred[0],
            color_space: f.color_space,
        })
}
#[cfg(test)]
mod color_format_tests {
    use super::*;
    #[test]
    fn refuses_silent_transfer_change() {
        let formats = [vk::SurfaceFormatKHR {
            format: vk::Format::B8G8R8A8_UNORM,
            color_space: vk::ColorSpaceKHR::SRGB_NONLINEAR,
        }];
        assert!(select_color_format(&formats, true).is_none());
        assert_eq!(
            select_color_format(&formats, false).unwrap().format,
            formats[0].format
        );
    }
    #[test]
    fn rejects_hdr_and_accepts_explicit_srgb_choice() {
        let mut formats = [vk::SurfaceFormatKHR {
            format: vk::Format::R8G8B8A8_SRGB,
            color_space: vk::ColorSpaceKHR::HDR10_ST2084_EXT,
        }];
        assert!(select_color_format(&formats, true).is_none());
        formats[0].color_space = vk::ColorSpaceKHR::SRGB_NONLINEAR;
        assert!(select_color_format(&formats, true).is_some());
        formats[0].format = vk::Format::UNDEFINED;
        assert_eq!(
            select_color_format(&formats, true).unwrap().format,
            vk::Format::B8G8R8A8_SRGB
        );
    }
}
