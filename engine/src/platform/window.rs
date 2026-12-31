
use std::{
    error::Error,
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};
use softbuffer::{
    Context, Surface
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window, WindowId},
};

use crate::rendering::{Color, Framebuffer};

// ==================================================
// APPLICATION
// ==================================================

struct App {
    // Ressources de la fenêtre
    window: Option<Arc<Window>>,
    context: Option<Context<OwnedDisplayHandle>>,
    surface: Option<Surface<OwnedDisplayHandle, Arc<Window>>>,

    // Ressources de rendu
    framebuffer: Framebuffer,

    // Gestion du temps
    last_update: Instant,
    frame_duration: Duration,

    // Données du jeu
    red_rectangle_x: f32,
    red_rectangle_speed: f32,
}

// ==================================================
// INITIALISATION
// ==================================================

impl App {
    fn new() -> Self {
        Self {
            window: None,
            context: None,
            surface: None,

            framebuffer: Framebuffer::new(800, 600),

            last_update: Instant::now(),
            frame_duration: Duration::from_secs_f64(1.0 / 60.0),

            red_rectangle_x: 50.0,
            red_rectangle_speed: 100.0,
        }
    }

    fn initialize_graphics(&mut self, event_loop: &ActiveEventLoop, ) -> Result<(), Box<dyn Error>> {
        // Création de la fenêtre
        let attributes = Window::default_attributes()
            .with_title("Vulpes Engine")
            .with_inner_size(PhysicalSize::new(800, 600))
            .with_resizable(false);

        let window = Arc::new(event_loop.create_window(attributes)?);

        // Création du contexte Softbuffer
        let context = Context::new(event_loop.owned_display_handle())?;

        // Création de la surface d'affichage
        let mut surface = Surface::new(&context, window.clone())?;

        surface.resize(
            NonZeroU32::new(800).unwrap(),
            NonZeroU32::new(600).unwrap(),
        )?;

        // Conservation des ressources
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);

        Ok(())
    }
}

// ==================================================
// GAME LOOP : UPDATE
// ==================================================

impl App {
    fn update(&mut self, delta_time: f32) {

        // Déplacement horizontal du rectangle rouge
        self.red_rectangle_x += self.red_rectangle_speed * delta_time;

    }
}

// ==================================================
// RENDERING
// ==================================================

impl App {
    fn render(&mut self) {

        // Effacement de l'image précédente
        self.framebuffer.clear(Color::BLACK);

        // Rectangle rouge mobile
        self.framebuffer.draw_rectangle(
            self.red_rectangle_x as u32,
            50,
            200,
            100,
            Color::RED,
        );

        // Rectangle vert fixe
        self.framebuffer.draw_rectangle(
            300,
            50,
            150,
            150,
            Color::GREEN,
        );

        // Cercle bleu fixe
        self.framebuffer.draw_circle(
            550,
            125,
            75,
            Color::BLUE,
        );
    }

    fn present(&mut self) {

        let Some(surface) = self.surface.as_mut() else {
            return;
        };

        let pixels = self.framebuffer.pixels();

        let mut buffer = match surface.buffer_mut() {
            Ok(buffer) => buffer,
            Err(error) => {
                eprintln!("Erreur d'accès au buffer : {error}");
                return;
            }
        };

        // Conversion des couleurs vers le format Softbuffer
        for (destination, source) in buffer.iter_mut().zip(pixels.iter()) {
            *destination =
                ((source.r as u32) << 16)
                | ((source.g as u32) << 8)
                | (source.b as u32);
        }

        // Affichage à l'écran
        if let Err(error) = buffer.present() {
            eprintln!("Erreur d'affichage : {error}");
        }
    }
}

// ==================================================
// GESTION DES ÉVÉNEMENTS
// ==================================================

impl ApplicationHandler for App {

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {

        if self.window.is_some() {
            return;
        }

        if let Err(error) = self.initialize_graphics(event_loop) {
            eprintln!("Erreur d'initialisation graphique : {error}");
            event_loop.exit();
            return;
        }

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {

            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::RedrawRequested => {
                self.present();
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {

        let now = Instant::now();

        // Calcul du Delta Time
        let delta_time = now
            .duration_since(self.last_update)
            .as_secs_f32();

        self.last_update = now;

        // Mise à jour du jeu
        self.update(delta_time);

        // Préparation de la nouvelle image
        self.render();

        // Demande d'affichage
        if let Some(window) = &self.window {
            window.request_redraw();
        }

        // Attente du prochain cycle
        event_loop.set_control_flow(
            ControlFlow::WaitUntil(now + self.frame_duration)
        );
    }
}

// ==================================================
// POINT D'ENTRÉE
// ==================================================

pub fn run() -> Result<(), Box<dyn Error>> {

    let event_loop = EventLoop::new()?;

    let mut app = App::new();

    event_loop.run_app(&mut app)?;

    Ok(())
}
