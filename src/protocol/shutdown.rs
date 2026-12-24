use std::{
  sync::atomic::{AtomicBool,Ordering},
  sync::{Mutex,OnceLock},
  time::Duration,
};

static SHUTDOWN_FLAG: AtomicBool = AtomicBool::new(false);
static SHUTDOWN_HOOKS: OnceLock<Mutex<Vec<Box<dyn Fn() + Send>>>> = OnceLock::new();
static HANDLER_REGISTERED: OnceLock<()> = OnceLock::new();

pub fn on_shutdown<F>(hook: F)
where F: Fn() + Send + 'static,
{
  let hooks = SHUTDOWN_HOOKS.get_or_init(|| Mutex::new(Vec::new()));
  if let Ok(mut guard) = hooks.lock() {
    guard.push(Box::new(hook));
  }
  HANDLER_REGISTERED.get_or_init(|| {
    if let Err(err) = ctrlc::set_handler(|| {
      trigger_shutdown();
    }) {
      log::error!("Failed to register Ctrl-C handler: {}", err);
    }
  });
}

pub fn trigger_shutdown() {
  if !SHUTDOWN_FLAG.swap(true, Ordering::SeqCst) {
    log::info!("Received termination signal, shutting down all subsystems...");
    if let Some(hooks) = SHUTDOWN_HOOKS.get() {
      if let Ok(guard) = hooks.lock() {
        for hook in guard.iter().rev() {
          hook();
        }
      }
    }
  }
}

pub fn is_shutting_down() -> bool {
  SHUTDOWN_FLAG.load(Ordering::SeqCst)
}

pub fn wait_for_shutdown() {
  while !is_shutting_down() {
    std::thread::sleep(Duration::from_millis(100));
  }
}

