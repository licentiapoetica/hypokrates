use std::cell::RefCell;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use futures_channel::oneshot;
use futures_util::io::{AsyncRead, AsyncWrite};
use js_sys::Uint8Array;
use send_wrapper::SendWrapper;
use url::Url;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::{BinaryType, MessageEvent, WebSocket};

#[derive(Default)]
struct Inbox {
    pending: Vec<u8>,
    closed: bool,
    reader: Option<Waker>,
}

struct Browser {
    socket: WebSocket,
    inbox: Rc<RefCell<Inbox>>,
    _on_open: Closure<dyn FnMut()>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_close: Closure<dyn FnMut()>,
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        self.socket.set_onerror(None);
        let _ = self.socket.close();
    }
}

/// The browser runs wasm on one thread, where `SendWrapper` makes the socket `Send`.
pub(super) struct Socket(SendWrapper<Browser>);

pub(super) fn connect(
    url: &Url,
    protocols: [&str; 2],
) -> impl Future<Output = Option<Socket>> + Send {
    SendWrapper::new(open(url.clone(), protocols.map(str::to_owned)))
}

async fn open(url: Url, protocols: [String; 2]) -> Option<Socket> {
    let offered = js_sys::Array::new();
    for protocol in &protocols {
        offered.push(&wasm_bindgen::JsValue::from_str(protocol));
    }
    let socket = WebSocket::new_with_str_sequence(url.as_str(), &offered).ok()?;
    socket.set_binary_type(BinaryType::Arraybuffer);
    let inbox = Rc::new(RefCell::new(Inbox::default()));

    let (opened_tx, opened_rx) = oneshot::channel();
    let opened_tx = Rc::new(RefCell::new(Some(opened_tx)));
    let on_open = {
        let opened = opened_tx.clone();
        Closure::<dyn FnMut()>::new(move || {
            if let Some(tx) = opened.borrow_mut().take() {
                let _ = tx.send(true);
            }
        })
    };
    let on_message = {
        let inbox = inbox.clone();
        Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            if let Ok(buffer) = event.data().dyn_into::<js_sys::ArrayBuffer>() {
                let mut inbox = inbox.borrow_mut();
                inbox
                    .pending
                    .extend_from_slice(&Uint8Array::new(&buffer).to_vec());
                if let Some(reader) = inbox.reader.take() {
                    reader.wake();
                }
            }
        })
    };
    let on_close = {
        let inbox = inbox.clone();
        Closure::<dyn FnMut()>::new(move || {
            if let Some(tx) = opened_tx.borrow_mut().take() {
                let _ = tx.send(false);
            }
            let mut inbox = inbox.borrow_mut();
            inbox.closed = true;
            if let Some(reader) = inbox.reader.take() {
                reader.wake();
            }
        })
    };
    socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    socket.set_onerror(Some(on_close.as_ref().unchecked_ref()));

    let browser = Browser {
        socket,
        inbox,
        _on_open: on_open,
        _on_message: on_message,
        _on_close: on_close,
    };
    opened_rx
        .await
        .ok()?
        .then(|| Socket(SendWrapper::new(browser)))
}

pub(super) fn sleep(duration: std::time::Duration) -> impl Future<Output = ()> + Send {
    futures_timer::Delay::new(duration)
}

impl AsyncRead for Socket {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        let mut inbox = self.0.inbox.borrow_mut();
        if !inbox.pending.is_empty() {
            return Poll::Ready(Ok(super::take(&mut inbox.pending, buf)));
        }
        if inbox.closed {
            return Poll::Ready(Ok(0));
        }
        inbox.reader = Some(cx.waker().clone());
        Poll::Pending
    }
}

impl AsyncWrite for Socket {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match self.0.socket.send_with_u8_array(buf) {
            Ok(()) => Poll::Ready(Ok(buf.len())),
            Err(_) => Poll::Ready(Err(io::ErrorKind::BrokenPipe.into())),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        let _ = self.0.socket.close();
        Poll::Ready(Ok(()))
    }
}
