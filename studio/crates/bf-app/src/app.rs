//! The app as eframe runs it: events in (`logic`), paint (`ui`), actions out.
//!
//! How a frame runs. `logic` (eframe calls it before every `ui`, and also while the window is hidden when a repaint
//! was asked for, so the engine's events are taken and the next queued video starts with nobody watching): take
//! every waiting engine event and apply it, carry out the effects, let the player move on and upload its new
//! picture, copy the player's view into the state, tell the engine when playback starts or stops, and turn the
//! writer's problems into notices. `ui`: the keys, then the panels, each screen pushing actions; then each action is
//! dispatched in order, logged, and its effects carried out. Every effect is carried out once: `Send` to the
//! engine, `Player` to the player, `SaveSettings` and `SaveQueue` to the writer.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::wgpu;
use egui::{TextureHandle, TextureOptions, Ui};

use crate::engine::{self, EngineConfig, STOP_WAIT};
use crate::model::history::History;
use crate::model::queue::Queue;
use crate::model::take::Frame;
use crate::model::{Notice, Settings};
use crate::preview::audio::{AudioOut, NO_DEVICE, NoAudio};
use crate::preview::player::{Now, Player};
use crate::preview::wall::WallPlayers;
use crate::screens::desk::{self, DeskLayout};
use crate::seam::fake::{self, Pace};
use crate::seam::{Command, EngineHandle, Waker};
use crate::state::{Action, AppState, Effect, ViewModel};
use crate::store::history::{load_history, starter as starter_history};
use crate::store::queue_file::load_queue;
use crate::store::settings::{default_settings, load_settings};
use crate::store::{Paths, Writer};
use crate::theme::{self, GROUND};

/// What the notice says when the PC gives the app no folder for its files.
pub const NO_FOLDER: &str =
    "This PC gave the app no folder for its settings, so changes are kept only until it closes.";
/// The most actions `log` holds.
pub const LOG_CAP: usize = 10_000;
/// How many of the newest actions `log` keeps when it reaches `LOG_CAP`.
pub const LOG_KEEP: usize = 5_000;
/// How a wall picture is drawn: pixel for pixel as large as it is, and smoothed where a narrow window makes it smaller,
/// so no letter in it loses a column.
const WALL_LOOK: TextureOptions = TextureOptions {
    minification: egui::TextureFilter::Linear,
    ..TextureOptions::NEAREST
};

/// What the app starts with, made in the creator passed to `eframe::run_native` (where the window's context
/// exists, so the engine's waker can wake it).
pub struct Boot {
    pub engine: EngineHandle,
    /// Where settings and the queue are saved; `None` when the PC gives the app no folder for them.
    pub writer: Option<Writer>,
    pub audio: Box<dyn AudioOut>,
    pub settings: Settings,
    pub queue: Queue,
    /// Every fight made (the matchup history).
    pub history: History,
    /// The request list an earlier start saved, and when (`store::requests::load_requests`).
    pub requests: Option<(String, u64)>,
    /// Each requested pair's last health check, as an earlier start saved it (`store::health::load_health`).
    pub health: crate::model::health::HealthBook,
    /// The autopilot's house rules, usual run and run, as an earlier start saved them
    /// (`store::autopilot::load_autopilot`).
    pub autopilot: crate::model::autopilot::AutopilotBook,
    /// Stage Dive's stages of the user's own, as an earlier start saved them (`store::stages::load_stages`).
    pub stages: crate::model::stages::StageBook,
    /// What loading the settings, the queue and the history had to say.
    pub notices: Vec<Notice>,
    /// The PC's cores.
    pub cores: usize,
}

/// The app's links to the world outside the interface.
enum Link {
    /// Paints the window's ground and nothing else (the harness's own checks).
    Blank,
    /// Screen tests: commands are kept for `sent`, player and store effects are dropped.
    Showing { sent: Vec<Command> },
    /// The running app.
    Live(Box<Live>),
}

/// What the running app talks to. The player lives as long as the app (dropping it joins its threads).
struct Live {
    engine: EngineHandle,
    writer: Option<Writer>,
    player: Player,
    /// Whether the preview or the review wall was playing when last looked at, so `PreviewBusy` is sent when it
    /// changes.
    playing: bool,
    /// The review wall's three players, made on the first wall effect (`make_wall`).
    wall: Option<WallPlayers>,
    /// What the wall's players are made with: the desk player's threads (each gets a third), their sound outputs,
    /// the app's clock and its waker.
    workers: usize,
    wall_audio: Box<dyn Fn() -> Box<dyn AudioOut>>,
    started: Instant,
    waker: Waker,
}

/// The running app.
pub struct BfApp {
    pub state: AppState,
    /// Where the regions were drawn in the last frame.
    pub layout: DeskLayout,
    /// Every action the screens pushed, in order, since the app was built. In a long session it never grows past
    /// `LOG_CAP`: at that size the oldest are dropped, keeping the newest `LOG_KEEP`.
    pub log: Vec<Action>,
    /// The longest one `logic` call or one action's dispatch has taken, in milliseconds.
    pub slowest_update_ms: f32,
    /// A note the status bar's right side shows in place of the roster's counts (`--fixtures`: "Sample data, not a
    /// real fight"). `None` shows the counts. It is not the status line, which `AppState::status` works out.
    pub status_note: Option<String>,
    /// The graphics card the window draws with, in words, when the start-up said ([`start_with`]); else `None`.
    pub adapter: Option<String>,
    link: Link,
    /// Effects waiting for the first `logic` (the start-up ones).
    pending: Vec<Effect>,
    /// The preview's one texture, 360 x 640, uploaded again for every picture the player gives.
    texture: Option<TextureHandle>,
    /// The review wall's three textures, one per player.
    wall_textures: [Option<TextureHandle>; 3],
    ctx: egui::Context,
    /// `shutdown` has run.
    closed: bool,
    /// `close` has run: whether the engine stopped in time.
    engine_stopped: Option<bool>,
}

/// Which engine the app runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    /// The real engine (`engine::spawn`): real fights, sound and videos.
    Real,
    /// The sample engine (`seam::fake`, at a real engine's pace): `--fixtures`.
    Sample,
}

/// How long the app's exit waits for the engine to stop: the engine's own wait for its threads, and a moment more.
pub const ENGINE_STOP: Duration = Duration::from_millis(STOP_WAIT.as_millis() as u64 + 500);

/// Where the real engine keeps its shortlists when the PC gives the app no folder of its own.
fn fallback_paths() -> Paths {
    Paths::under(&std::env::temp_dir().join("BALLFIGHT Studio"))
}

/// What the real engine is started with: the settings' workers, the app's storage `paths` (or, when the PC gives the
/// app none, a folder under the system temp folder for the shortlists), every frame of a video, no limit on the
/// seeds a search checks, and the settings' stop for its fits.
pub fn real_config(settings: &Settings, paths: Option<Paths>) -> EngineConfig {
    EngineConfig {
        workers: settings.workers,
        paths: paths.unwrap_or_else(fallback_paths),
        clip: None,
        search_limit: None,
        search_stop: settings.search_stop.fits(),
    }
}

/// Builds the real app in the creator passed to `eframe::run_native`: the settings and the queue, read once
/// through `paths` (the same `paths` the writer is started with), their notices kept to be shown, the engine
/// `kind` names woken through the window's context (the real one with the settings' workers, the same `paths`, every
/// frame of a video and no limit on a search), and the sound output that `open_audio` gives (it may wait up to 3 s
/// for the device here, once). `BfApp::new` then installs the theme: the one call on this path. The state's first
/// effects ask the engine for the roster, ffmpeg and the output folder.
pub fn start(
    cc: &eframe::CreationContext<'_>,
    paths: Option<Paths>,
    open_audio: impl Fn() -> Box<dyn AudioOut> + 'static,
    kind: EngineKind,
) -> BfApp {
    start_with(cc, paths, open_audio, kind, Started::default())
}

/// What `main`'s start-up steps found before the app was built, for [`start_with`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Started {
    /// Notices the start-up has for the person (an update finished or taken back, a data folder that cannot be
    /// written, drawing without a graphics card), shown after the ones loading the settings and the queue give.
    pub notices: Vec<String>,
    /// The graphics card the window draws with, in words (`startup::window_graphics`); kept as [`BfApp::adapter`].
    pub adapter: Option<String>,
}

/// [`start`], with what the start-up found: its notices are shown after the settings' and the queue's, and the
/// adapter line is kept in [`BfApp::adapter`].
pub fn start_with(
    cc: &eframe::CreationContext<'_>,
    paths: Option<Paths>,
    open_audio: impl Fn() -> Box<dyn AudioOut> + 'static,
    kind: EngineKind,
    started: Started,
) -> BfApp {
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    engine::files::set_parent_window(cc);
    let mut notices = Vec::new();
    let (settings, queue, history, requests, health, autopilot, stages, writer) = match paths.clone() {
        Some(paths) => {
            let (settings, settings_notice) = load_settings(&paths.settings(), cores);
            let (queue, queue_notice) = load_queue(&paths.queue());
            let (history, history_notice) = load_history(&paths.history());
            let requests = crate::store::requests::load_requests(&paths.requests());
            let (health, health_notice) = crate::store::health::load_health(&paths.health());
            let (autopilot, autopilot_notice) = crate::store::autopilot::load_autopilot(&paths.autopilot());
            let (stages, stages_notice) = crate::store::stages::load_stages(&paths.stages());
            notices.extend(settings_notice);
            notices.extend(queue_notice);
            notices.extend(history_notice);
            notices.extend(health_notice);
            notices.extend(autopilot_notice);
            notices.extend(stages_notice);
            (
                settings,
                queue,
                history,
                requests,
                health,
                autopilot,
                stages,
                Some(Writer::start(paths)),
            )
        }
        None => {
            notices.push(Notice {
                text: NO_FOLDER.to_string(),
            });
            let health = Default::default();
            (
                default_settings(cores),
                Queue::new(),
                starter_history(),
                None,
                health,
                Default::default(),
                Default::default(),
                None,
            )
        }
    };
    let engine = match kind {
        EngineKind::Real => engine::spawn(waker(&cc.egui_ctx), real_config(&settings, paths)),
        EngineKind::Sample => fake::spawn(waker(&cc.egui_ctx), Pace::Live),
    };
    notices.extend(started.notices.into_iter().map(|text| Notice { text }));
    let boot = Boot {
        engine,
        writer,
        audio: open_audio(),
        settings,
        queue,
        history,
        requests,
        health,
        autopilot,
        stages,
        notices,
        cores,
    };
    let mut app = BfApp::new(cc, boot);
    app.adapter = started.adapter;
    // The review wall's players open their own sound outputs the same way, when the wall is first used.
    if let Link::Live(live) = &mut app.link {
        live.wall_audio = Box::new(open_audio);
    }
    app
}

/// Has the window draw with DirectX 12 alone on a PC that has a DirectX 12 graphics card, keeping wgpu's default
/// set of backends only on one that has none, or when `WGPU_BACKEND` names the backends (for tracking a graphics
/// problem down). Called on `NativeOptions::wgpu_options` before `eframe::run_native`.
///
/// Why: wgpu's default set also starts Vulkan and OpenGL, and starting the Vulkan loader pulls every "implicit
/// layer" registered on the PC into the process: the overlay and capture hooks of programs such as Overwolf, OBS,
/// Steam and Epic, and with OpenGL more driver DLLs. The window never draws through them. Such a hook is the suspect
/// (not proven) for a rare crash while the UI test program closes (Task 24d), so the Studio keeps them out of its
/// process. The tests do the same in `tests/ui/common.rs`.
pub fn prefer_dx12(options: &mut eframe::egui_wgpu::WgpuConfiguration) {
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        let default = setup.instance_descriptor.backends;
        setup.instance_descriptor.backends = backends(wgpu::Backends::from_env(), has_dx12_card, default);
    }
}

/// The backends to start: those `WGPU_BACKEND` names (`env`), else DirectX 12 alone when `has_dx12` says this PC
/// has a DirectX 12 graphics card, else `default`.
pub fn backends(
    env: Option<wgpu::Backends>,
    has_dx12: impl FnOnce() -> bool,
    default: wgpu::Backends,
) -> wgpu::Backends {
    match env {
        Some(chosen) => chosen,
        None if has_dx12() => wgpu::Backends::DX12,
        None => default,
    }
}

/// Whether DirectX 12 offers a graphics card on this PC. The software adapter (WARP) that Windows always offers does
/// not count: a PC with nothing better keeps the default set, which may find a card through Vulkan or OpenGL.
fn has_dx12_card() -> bool {
    if !cfg!(windows) {
        return false;
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    ready(instance.enumerate_adapters(wgpu::Backends::DX12))
        .iter()
        .any(|adapter| adapter.get_info().device_type != wgpu::DeviceType::Cpu)
}

/// The output of `future`, which on a native backend is ready when first polled (wgpu lists the adapters before it
/// returns the future).
fn ready<F: std::future::Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::yield_now();
    }
}

/// Puts the calling thread (the interface's: `BfApp::new` runs on it) above the app's other threads on Windows, so
/// the preview's drawing threads, a render and its ffmpeg, which can keep every core busy together, never keep the
/// interface waiting for a turn on a core. It changes nothing else: the work threads still use every core the
/// interface leaves.
fn interface_first() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
        };
        // SAFETY: `GetCurrentThread` returns a pseudo handle that is always valid for the calling thread and never
        // needs closing; `SetThreadPriority` only reads it. A refusal leaves the priority as it was.
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
    }
}
/// Asks the window to repaint, from any thread: `logic` then runs even while the window is minimised.
fn waker(ctx: &egui::Context) -> Waker {
    let ctx = ctx.clone();
    Arc::new(move || ctx.request_repaint())
}

impl BfApp {
    /// The app on `boot`: the theme installed, the state made, the player started with the settings' `workers` as
    /// its threads. The state's start-up effects are carried out by the first `logic`.
    pub fn new(cc: &eframe::CreationContext<'_>, boot: Boot) -> BfApp {
        interface_first();
        theme::install(&cc.egui_ctx);
        let workers = boot.settings.workers;
        let (mut state, pending) = AppState::new(boot.settings, boot.queue, boot.notices, boot.cores);
        state.vm.history = boot.history;
        if let Some((text, saved)) = boot.requests {
            state.show_saved_requests(text, saved);
        }
        state.set_health_book(boot.health);
        state.set_stages(boot.stages);
        // The PC's own idle reading (autopilot timing); tests keep the state's default, which never says.
        state.set_idle(crate::state::timing::Idle::system());
        state.set_autopilot_book(boot.autopilot);
        let started = Instant::now();
        let now: Now = Box::new(move || started.elapsed());
        let player = Player::new(workers, boot.audio, now, waker(&cc.egui_ctx));
        let live = Live {
            engine: boot.engine,
            writer: boot.writer,
            player,
            playing: false,
            wall: None,
            workers,
            wall_audio: Box::new(|| Box::new(NoAudio::new(NO_DEVICE))),
            started,
            waker: waker(&cc.egui_ctx),
        };
        BfApp::with(cc, state, Link::Live(Box::new(live)), pending)
    }

    /// The app showing `vm` as given, for screen tests. Actions are dispatched, so the state changes as it
    /// would, but their effects are not carried out: commands are kept for `sent`, player and store effects are
    /// dropped, and the view model's transport stays what it was given. The preview has a picture only once
    /// `show_frame` gives it one.
    pub fn showing(cc: &eframe::CreationContext<'_>, vm: ViewModel) -> BfApp {
        theme::install(&cc.egui_ctx);
        let link = Link::Showing { sent: Vec::new() };
        BfApp::with(cc, AppState::showing(vm), link, Vec::new())
    }

    /// An app that only paints the window's ground.
    pub fn blank(cc: &eframe::CreationContext<'_>) -> BfApp {
        let settings = Settings {
            output_folder: std::path::PathBuf::new(),
            workers: 1,
            encode: crate::model::EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        };
        let (state, _) = AppState::new(settings, Queue::new(), Vec::new(), 1);
        BfApp::with(cc, state, Link::Blank, Vec::new())
    }

    fn with(cc: &eframe::CreationContext<'_>, state: AppState, link: Link, pending: Vec<Effect>) -> BfApp {
        BfApp {
            state,
            layout: DeskLayout::NONE,
            log: Vec::new(),
            slowest_update_ms: 0.0,
            status_note: None,
            adapter: None,
            link,
            pending,
            texture: None,
            wall_textures: [None, None, None],
            ctx: cc.egui_ctx.clone(),
            closed: false,
            engine_stopped: None,
        }
    }

    /// In `showing` mode: the commands sent since the last call. Empty in any other mode.
    pub fn sent(&mut self) -> Vec<Command> {
        match &mut self.link {
            Link::Showing { sent } => std::mem::take(sent),
            _ => Vec::new(),
        }
    }

    /// Loads `frame` into the preview texture (one upload, nearest sampling). A frame whose pixels do not fill it
    /// is ignored.
    pub fn show_frame(&mut self, frame: Frame) {
        let (w, h) = (frame.w as usize, frame.h as usize);
        if w == 0 || h == 0 || frame.rgb.len() != w * h * 3 {
            return;
        }
        let image = egui::ColorImage::from_rgb([w, h], &frame.rgb);
        match &mut self.texture {
            Some(texture) => texture.set(image, TextureOptions::NEAREST),
            None => self.texture = Some(self.ctx.load_texture("preview", image, TextureOptions::NEAREST)),
        }
    }

    /// Takes one thing the owner did, as a screen pushing it would: dispatches it, logs it and carries out its
    /// effects.
    pub fn act(&mut self, action: Action) {
        let began = Instant::now();
        let effects = self.state.dispatch(action.clone());
        carry_out(&mut self.link, effects);
        if self.log.len() >= LOG_CAP {
            self.log.drain(..LOG_CAP - LOG_KEEP);
        }
        self.log.push(action);
        self.note(began);
    }

    /// The app's exit (`on_exit`): [`BfApp::shutdown`], then a wait of up to [`ENGINE_STOP`] for the engine to
    /// stop, so a render, and the ffmpeg it started, never outlives the window. Returns whether the engine stopped
    /// in time (always true when the app has no engine). It does its work once; `Drop` calls it too.
    pub fn close(&mut self) -> bool {
        if let Some(stopped) = self.engine_stopped {
            return stopped;
        }
        self.shutdown();
        let stopped = match &self.link {
            Link::Live(live) => live.engine.stop(ENGINE_STOP),
            _ => true,
        };
        self.engine_stopped = Some(stopped);
        stopped
    }

    /// Tells the engine the app is closing and waits until everything asked to be saved is on disk. `close` calls
    /// it; it does its work once.
    pub fn shutdown(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        match &mut self.link {
            Link::Live(live) => {
                live.engine.send(Command::Shutdown);
                if let Some(writer) = &live.writer {
                    writer.flush();
                    for text in writer.problems() {
                        self.state.vm.notices.push(Notice { text });
                    }
                }
            }
            Link::Showing { sent } => sent.push(Command::Shutdown),
            Link::Blank => {}
        }
    }

    /// Whether the stage shows a picture now (a title card, or a frame of the take).
    pub fn has_picture(&self) -> bool {
        self.picture().is_some()
    }

    /// Whether each of the review wall's three players has a picture to show (the guide's wall picture waits for
    /// it).
    pub fn wall_has_pictures(&self) -> bool {
        self.wall_pictures().iter().all(Option::is_some)
    }

    /// The picture to show: the texture once something is to be shown (the player says so; in `showing` mode once
    /// `show_frame` has given one).
    fn picture(&self) -> Option<TextureHandle> {
        let shown = match &self.link {
            Link::Live(live) => live.player.has_picture(),
            _ => true,
        };
        self.texture.clone().filter(|_| shown)
    }

    /// The review wall's players, once a frame: their new pictures into their textures, and the stills rule (when
    /// the muted ones are too slow while Review shows, they show their card frames until the next pair).
    fn wall_logic(&mut self, ctx: &egui::Context) {
        let Link::Live(live) = &mut self.link else {
            return;
        };
        let Some(wall) = &mut live.wall else {
            return;
        };
        let pictures = wall.tick();
        if wall.wants_repaint() {
            ctx.request_repaint();
        }
        let slow = wall.too_slow();
        for (slot, frame) in pictures.into_iter().enumerate() {
            if let Some(frame) = frame {
                self.wall_frame(slot, frame);
            }
        }
        let review = &self.state.vm.review;
        if slow && self.state.vm.view == crate::model::View::Review && review.pair.is_some() && !review.stills {
            self.act(Action::Wall(crate::state::review::WallAction::Stills));
        }
    }

    /// Loads `frame` into the wall texture of `slot`. A frame whose pixels do not fill it is ignored.
    fn wall_frame(&mut self, slot: usize, frame: Frame) {
        let (w, h) = (frame.w as usize, frame.h as usize);
        if w == 0 || h == 0 || frame.rgb.len() != w * h * 3 {
            return;
        }
        let image = egui::ColorImage::from_rgb([w, h], &frame.rgb);
        match &mut self.wall_textures[slot] {
            Some(texture) => texture.set(image, WALL_LOOK),
            None => {
                let name = format!("wall {slot}");
                self.wall_textures[slot] = Some(self.ctx.load_texture(name, image, WALL_LOOK));
            }
        }
    }

    /// The wall's three pictures: each texture once its player has a picture to show.
    fn wall_pictures(&self) -> [Option<TextureHandle>; 3] {
        let shown = |slot: usize| match &self.link {
            Link::Live(live) => live.wall.as_ref().is_some_and(|w| w.has_picture(slot)),
            _ => true,
        };
        [0, 1, 2].map(|slot| self.wall_textures[slot].clone().filter(|_| shown(slot)))
    }

    fn note(&mut self, began: Instant) {
        let ms = began.elapsed().as_secs_f32() * 1000.0;
        self.slowest_update_ms = self.slowest_update_ms.max(ms);
    }
}

/// The review wall's three players, made the first time the wall is used: each with a third of the desk player's
/// threads (at least one) and its own sound output.
fn make_wall(live: &mut Live) -> &mut WallPlayers {
    live.wall.get_or_insert_with(|| {
        let started = live.started;
        let audio = [(); 3].map(|()| (live.wall_audio)());
        WallPlayers::new(
            (live.workers / 3).max(1),
            audio,
            Arc::new(move || started.elapsed()),
            live.waker.clone(),
        )
    })
}

/// Carries out `effects`, each once.
fn carry_out(link: &mut Link, effects: Vec<Effect>) {
    for effect in effects {
        match (&mut *link, effect) {
            (Link::Live(live), Effect::Send(command)) => live.engine.send(command),
            (Link::Live(live), Effect::Player(cmd)) => live.player.run(cmd),
            (Link::Live(live), Effect::SaveSettings(settings)) => {
                if let Some(writer) = &live.writer {
                    writer.settings(&settings);
                }
            }
            (Link::Live(live), Effect::SaveQueue(queue)) => {
                if let Some(writer) = &live.writer {
                    writer.queue(&queue);
                }
            }
            (Link::Live(live), Effect::SaveHistory(history)) => {
                if let Some(writer) = &live.writer {
                    writer.history(&history);
                }
            }
            (Link::Live(live), Effect::SaveRequests(json)) => {
                if let Some(writer) = &live.writer {
                    writer.requests(&json);
                }
            }
            (Link::Live(live), Effect::SaveHealth(book)) => {
                if let Some(writer) = &live.writer {
                    writer.health(&book);
                }
            }
            (Link::Live(live), Effect::SaveAutopilot(book)) => {
                if let Some(writer) = &live.writer {
                    writer.autopilot(&book);
                }
            }
            (Link::Live(live), Effect::SaveStages(book)) => {
                if let Some(writer) = &live.writer {
                    writer.stages(&book);
                }
            }
            (Link::Live(live), Effect::Wall(cmd)) => make_wall(live).run(cmd),
            (Link::Live(_), Effect::KeepAwake(on)) => crate::platform::keep_awake(on),
            (Link::Showing { sent }, Effect::Send(command)) => sent.push(command),
            (Link::Showing { .. } | Link::Blank, _) => {}
        }
    }
}

impl Drop for BfApp {
    /// A dropped app closes as its window would (`close`, which does its work once): also when the interface thread
    /// panicked or the window ended without `on_exit`, the engine is stopped, and waited for, before the process
    /// exits.
    fn drop(&mut self) {
        self.close();
    }
}

impl eframe::App for BfApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let began = Instant::now();
        let pending = std::mem::take(&mut self.pending);
        carry_out(&mut self.link, pending);
        if let Link::Live(live) = &mut self.link {
            let events: Vec<_> = std::iter::from_fn(|| live.engine.poll()).collect();
            for event in events {
                let effects = self.state.apply(event);
                carry_out(&mut self.link, effects);
            }
        }
        // What the frame's poll of the upkeep gave (a request list to save), carried out once the link is free.
        let mut later = Vec::new();
        if let Link::Live(live) = &mut self.link {
            let picture = live.player.tick();
            let view = live.player.view();
            let playing = view.playing || self.state.wall_playing();
            if playing != live.playing {
                live.playing = playing;
                live.engine.send(Command::PreviewBusy(playing));
            }
            self.state.player_view(view, live.player.failed_frame());
            self.state.poll_upkeep();
            later = self.state.take_later();
            if let Some(writer) = &live.writer {
                for text in writer.problems() {
                    self.state.vm.notices.push(Notice { text });
                }
            }
            if live.player.wants_repaint() {
                ctx.request_repaint();
            }
            // A held video or the usual run waits for a time: look again within 15 s, even with no input.
            if self.state.waiting_for_time() {
                ctx.request_repaint_after(std::time::Duration::from_secs(15));
            }
            if let Some(frame) = picture {
                self.show_frame(frame);
            }
        }
        carry_out(&mut self.link, later);
        self.wall_logic(ctx);
        self.note(began);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        if matches!(self.link, Link::Blank) {
            ui.painter().rect_filled(ui.max_rect(), 0.0, GROUND);
            return;
        }
        let mut out = Vec::new();
        desk::keys(ui.ctx(), &self.state.vm, &mut out);
        let picture = self.picture();
        let note = self.status_note.as_deref();
        let wall = self.wall_pictures();
        let wall = [wall[0].as_ref(), wall[1].as_ref(), wall[2].as_ref()];
        self.layout = desk::show(ui, &self.state.vm, note, picture.as_ref(), wall, &mut out);
        // The frame was drawn from the state before these actions: draw the next one from after. Asks for pictures
        // change nothing on screen until their answers come (which wake the app themselves), and are pushed every
        // frame until then, so they alone ask for no frame.
        if out
            .iter()
            .any(|a| !matches!(a, Action::PreviewsWanted | Action::PageWanted | Action::CardsShown(_)))
        {
            ui.ctx().request_repaint();
        }
        for action in out {
            self.act(action);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        GROUND.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_engine_renders_whole_videos_with_the_settings_workers() {
        let settings = Settings {
            output_folder: std::path::PathBuf::from("Videos"),
            workers: 7,
            encode: crate::model::EncodeChoice::Best,
            search_stop: crate::model::SearchStop::Fits1000,
            frame_rate: crate::model::FrameRate::Fps30,
            rematch_text: true,
            intro: Default::default(),
            number_size: 100,
            bar: Default::default(),
        };
        let paths = Paths::under(std::path::Path::new("studio data"));
        let config = real_config(&settings, Some(paths.clone()));
        assert_eq!(
            config,
            EngineConfig {
                workers: 7,
                paths,
                clip: None,
                search_limit: None,
                search_stop: Some(1_000),
            }
        );
        // No folder from the PC: the shortlists go under the temp folder.
        let config = real_config(&settings, None);
        assert_eq!(
            config.paths,
            Paths::under(&std::env::temp_dir().join("BALLFIGHT Studio"))
        );
        assert_eq!((config.clip, config.search_limit, config.workers), (None, None, 7));
    }

    #[cfg(windows)]
    #[test]
    fn the_interface_thread_comes_first() {
        use windows_sys::Win32::System::Threading::{
            GetCurrentThread, GetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
        };
        let priority = || {
            // SAFETY: the calling thread's pseudo handle is always valid and only read.
            unsafe { GetThreadPriority(GetCurrentThread()) }
        };
        let (before, after) = std::thread::spawn(move || {
            let before = priority();
            interface_first();
            (before, priority())
        })
        .join()
        .unwrap();
        assert_eq!(before, THREAD_PRIORITY_NORMAL);
        assert_eq!(after, THREAD_PRIORITY_ABOVE_NORMAL);
    }
    #[test]
    fn dx12_alone_where_the_pc_has_a_dx12_card() {
        let default = wgpu::Backends::PRIMARY | wgpu::Backends::GL;
        assert_eq!(backends(None, || true, default), wgpu::Backends::DX12);
        assert_eq!(
            backends(None, || false, default),
            default,
            "no DirectX 12 card: the default set"
        );
        let named = wgpu::Backends::VULKAN;
        let never = || -> bool { panic!("WGPU_BACKEND wins without a look at the cards") };
        assert_eq!(backends(Some(named), never, default), named);
    }
}
