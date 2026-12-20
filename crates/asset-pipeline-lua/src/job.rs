use std::{
    fmt,
    sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError},
    thread,
    time::{Duration, Instant},
};

use mlua::{Error, Function, Lua, MultiValue, Result, UserData, UserDataMethods, Value};

// When polled rapidly in a tight standalone coroutine loop, wait briefly on
// the channel instead of spinning CPU. When polled once per frame from a live
// loop, try_recv returns immediately without blocking the render thread.
const SPIN_THRESHOLD: Duration = Duration::from_millis(2);
const IDLE_WAIT: Duration = Duration::from_millis(5);

struct Job<T> {
    rx: Receiver<std::result::Result<T, String>>,
    ready: Option<std::result::Result<T, String>>,
    last_poll: Option<Instant>,
    convert: fn(&Lua, T) -> Result<Value>,
}

impl<T: Send + 'static> UserData for Job<T> {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method_mut("poll", |_, this, ()| {
            if this.ready.is_some() {
                return Ok(true);
            }

            let now = Instant::now();
            let rapid = this
                .last_poll
                .is_some_and(|prev| now.duration_since(prev) < SPIN_THRESHOLD);
            this.last_poll = Some(now);

            let received = if rapid {
                match this.rx.recv_timeout(IDLE_WAIT) {
                    Ok(value) => Some(value),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => {
                        return Err(Error::runtime("Asset worker thread exited unexpectedly"));
                    }
                }
            } else {
                match this.rx.try_recv() {
                    Ok(value) => Some(value),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => {
                        return Err(Error::runtime("Asset worker thread exited unexpectedly"));
                    }
                }
            };

            if let Some(value) = received {
                this.ready = Some(value);
                return Ok(true);
            }

            Ok(false)
        });

        methods.add_method_mut("finish", |lua, this, ()| {
            let result = match this.ready.take() {
                Some(result) => result,
                None => this
                    .rx
                    .recv()
                    .map_err(|_| Error::runtime("Asset worker thread exited unexpectedly"))?,
            };

            let value = result.map_err(Error::runtime)?;
            (this.convert)(lua, value)
        });
    }
}

pub(super) fn wrap(
    lua: &Lua,
    start: impl Fn(&Lua, MultiValue) -> Result<Value> + 'static,
) -> Result<Function> {
    let starter = lua.create_function(start)?;
    let wrapper: Function = lua
        .load(
            r#"
            local start = ...
            local isyieldable = coroutine.isyieldable
            local yield = coroutine.yield

            return function(...)
                local job = start(...)
                if isyieldable() then
                    while not job:poll() do
                        yield()
                    end
                end
                return job:finish()
            end
            "#,
        )
        .set_name("asset-pipeline:await")
        .call(starter)?;

    Ok(wrapper)
}

pub(super) fn spawn<T: Send + 'static, E: fmt::Display>(
    lua: &Lua,
    convert: fn(&Lua, T) -> Result<Value>,
    work: impl FnOnce() -> std::result::Result<T, E> + Send + 'static,
) -> Result<Value> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let outcome = work().map_err(|error| format!("{error:#}"));
        let _ = tx.send(outcome);
    });

    Ok(Value::UserData(lua.create_userdata(Job {
        rx,
        ready: None,
        last_poll: None,
        convert,
    })?))
}
