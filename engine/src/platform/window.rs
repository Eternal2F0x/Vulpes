
use std::{
    error::Error,
    num::NonZeroU32,
    sync::Arc,
};

use softbuffer::{Context, Surface};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle},
    window::{Window, WindowId},
};

use crate::rendering::{Color, Framebuffer};

struct App {
    window: Option<Arc<Window>>,
    context: Option<Context<OwnedDisplayHandle>>,
    surface: Option<Surface<OwnedDisplayHandle, Arc<Window>>>,
    framebuffer: Framebuffer,
}

impl Default for App {
    fn default() -> Self {
        let mut framebuffer = Framebuffer::new(800, 600);

        framebuffer.draw_rectangle(50, 50, 200, 100, Color::RED);
        framebuffer.draw_rectangle(300, 50, 150, 150, Color::GREEN);
        framebuffer.draw_circle(550, 125, 75, Color::BLUE);

        Self {
            window: None,
            context: None,
            surface: None,
            framebuffer,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Vulpes Engine")
            .with_inner_size(PhysicalSize::new(800, 600))
            .with_resizable(false);

        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                eprintln!("Erreur de création de fenêtre : {error}");
                event_loop.exit();
                return;
            }
        };

        let context = match Context::new(event_loop.owned_display_handle()) {
            Ok(context) => context,
            Err(error) => {
                eprintln!("Erreur de création du contexte : {error}");
                event_loop.exit();
                return;
            }
        };

        let mut surface = match Surface::new(&context, window.clone()) {
            Ok(surface) => surface,
            Err(error) => {
                eprintln!("Erreur de création de la surface : {error}");
                event_loop.exit();
                return;
            }
        };

        let width = NonZeroU32::new(800).unwrap();
        let height = NonZeroU32::new(600).unwrap();

        if let Err(error) = surface.resize(width, height) {
            eprintln!("Erreur de dimensionnement : {error}");
            event_loop.exit();
            return;
        }

        // On conserve les ressources de l'application.
        self.window = Some(window.clone());
        self.context = Some(context);
        self.surface = Some(surface);

        window.request_redraw();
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

                let Some(surface) = self.surface.as_mut() else {
                    return;
                };

                let pixels = self.framebuffer.pixels();

                let mut buffer = match surface.buffer_mut() {
                    Ok(buffer) => buffer,
                    Err(error) => {
                        eprintln!("Erreur d'accès au buffer : {error}");
                        event_loop.exit();
                        return;
                    }
                };

                for (destination, source) in buffer.iter_mut().zip(pixels.iter()) {
                    *destination =
                        ((source.r as u32) << 16)
                        | ((source.g as u32) << 8)
                        | (source.b as u32);
                }

                if let Err(error) = buffer.present() {
                    eprintln!("Erreur d'affichage : {error}");
                    event_loop.exit();
                }
            }

            _ => {}
        }
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::new()?;
    let mut app = App::default();

    event_loop.run_app(&mut app)?;

    Ok(())
}
