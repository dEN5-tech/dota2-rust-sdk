use alloc::boxed::Box;
use alloc::collections::{BTreeMap, VecDeque};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::dota_net::{PlayerId, MAX_PLAYERS};
use crate::game;
use crate::kv_store::MatchNetTable;
use crate::tables::LuaTable;

pub type SocketHandler = Box<dyn FnMut(&mut SocketContext, &str)>;
pub type AckHandler = Box<dyn FnMut(PlayerId, &str)>;

#[derive(Clone, Debug)]
struct SocketSession {
    connected: bool,
    rooms: Vec<String>,
}

impl SocketSession {
    const fn new() -> Self {
        Self {
            connected: false,
            rooms: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
enum OutboundTarget {
    All,
    Player(PlayerId),
    Except(PlayerId),
    Room(String),
}

struct OutboundFrame {
    target: OutboundTarget,
    namespace: String,
    event: String,
    payload: String,
    ack_id: Option<u32>,
    unreliable_net_table: bool,
}

struct InboundFrame {
    player_id: PlayerId,
    namespace: String,
    event: String,
    payload: String,
    ack_id: Option<u32>,
}

/// Per-event context passed to `io.on("event", |ctx, payload| ...)` handlers,
/// mirroring Socket.IO's `socket` object (`id`, `join`, `leave`, `emit`, `broadcast`, `to`).
pub struct SocketContext<'a> {
    player_id: PlayerId,
    namespace: String,
    server: &'a mut SocketIoInner,
}

impl<'a> SocketContext<'a> {
    #[inline]
    pub const fn id(&self) -> PlayerId {
        self.player_id
    }

    #[inline]
    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn join(&mut self, room: &str) {
        self.server.join_room(self.player_id, room);
    }

    pub fn leave(&mut self, room: &str) {
        self.server.leave_room(self.player_id, room);
    }

    pub fn in_room(&self, room: &str) -> bool {
        self.server.is_in_room(self.player_id, room)
    }

    /// Emits an event directly back to this socket's player.
    pub fn emit(&mut self, event: &str, payload: &str) {
        self.server.queue_frame(
            OutboundTarget::Player(self.player_id),
            &self.namespace,
            event,
            payload,
            None,
            false,
        );
    }

    /// Emits to all connected sockets except the current sender.
    pub fn broadcast(&mut self, event: &str, payload: &str) {
        self.server.queue_frame(
            OutboundTarget::Except(self.player_id),
            &self.namespace,
            event,
            payload,
            None,
            false,
        );
    }

    /// Emits to all sockets in `room`.
    pub fn to(&mut self, room: &str, event: &str, payload: &str) {
        self.server.queue_frame(
            OutboundTarget::Room(room.to_string()),
            &self.namespace,
            event,
            payload,
            None,
            false,
        );
    }
}

/// Room-scoped emitter returned by `io.to("room")` / `io.in_room("room")`.
pub struct RoomEmitter<'a> {
    server: &'a mut SocketIoServer,
    namespace: String,
    room: String,
}

impl<'a> RoomEmitter<'a> {
    pub fn emit(self, event: &str, payload: &str) {
        self.server.inner.queue_frame(
            OutboundTarget::Room(self.room),
            &self.namespace,
            event,
            payload,
            None,
            false,
        );
    }
}

/// Namespace-scoped view returned by `io.of("/chat")`.
pub struct NamespaceEmitter<'a> {
    server: &'a mut SocketIoServer,
    namespace: String,
}

impl<'a> NamespaceEmitter<'a> {
    pub fn on<F>(&mut self, event: &str, handler: F)
    where
        F: FnMut(&mut SocketContext, &str) + 'static,
    {
        self.server.on_ns(&self.namespace, event, handler);
    }

    pub fn emit(&mut self, event: &str, payload: &str) {
        self.server.inner.queue_frame(
            OutboundTarget::All,
            &self.namespace,
            event,
            payload,
            None,
            false,
        );
    }

    pub fn to(&mut self, room: &str) -> RoomEmitter<'_> {
        RoomEmitter {
            server: self.server,
            namespace: self.namespace.clone(),
            room: room.to_string(),
        }
    }
}

struct SocketIoInner {
    sessions: [SocketSession; MAX_PLAYERS],
    egress: VecDeque<OutboundFrame>,
    next_ack_id: u32,
    pending_acks: BTreeMap<u32, AckHandler>,
}

impl SocketIoInner {
    const fn new() -> Self {
        const EMPTY: SocketSession = SocketSession::new();
        Self {
            sessions: [EMPTY; MAX_PLAYERS],
            egress: VecDeque::new(),
            next_ack_id: 1,
            pending_acks: BTreeMap::new(),
        }
    }

    fn join_room(&mut self, player_id: PlayerId, room: &str) {
        let rooms = &mut self.sessions[player_id.0 as usize].rooms;
        if !rooms.iter().any(|r| r == room) {
            rooms.push(room.to_string());
        }
    }

    fn leave_room(&mut self, player_id: PlayerId, room: &str) {
        let rooms = &mut self.sessions[player_id.0 as usize].rooms;
        rooms.retain(|r| r != room);
    }

    fn is_in_room(&self, player_id: PlayerId, room: &str) -> bool {
        self.sessions[player_id.0 as usize]
            .rooms
            .iter()
            .any(|r| r == room)
    }

    fn queue_frame(
        &mut self,
        target: OutboundTarget,
        namespace: &str,
        event: &str,
        payload: &str,
        ack_id: Option<u32>,
        unreliable_net_table: bool,
    ) {
        self.egress.push_back(OutboundFrame {
            target,
            namespace: namespace.to_string(),
            event: event.to_string(),
            payload: payload.to_string(),
            ack_id,
            unreliable_net_table,
        });
    }
}

/// Socket.IO-style server facade for Dota 2 VScript (`#![no_std]` + `alloc`, Spider `lua-jit-dota`).
/// Supports namespaces (`of`), rooms (`join`/`leave`/`to`), broadcasts, unreliable NetTable snapshots,
/// and request-response acks (`emit_with_ack` / `push_ack`).
pub struct SocketIoServer {
    inner: SocketIoInner,
    handlers: BTreeMap<(String, String), SocketHandler>,
    ingress: VecDeque<InboundFrame>,
}

impl SocketIoServer {
    pub const fn new() -> Self {
        Self {
            inner: SocketIoInner::new(),
            handlers: BTreeMap::new(),
            ingress: VecDeque::new(),
        }
    }

    pub fn on_connect(&mut self, player_id: PlayerId) {
        let s = &mut self.inner.sessions[player_id.0 as usize];
        s.connected = true;
        s.rooms.clear();
    }

    pub fn on_disconnect(&mut self, player_id: PlayerId) {
        let s = &mut self.inner.sessions[player_id.0 as usize];
        s.connected = false;
        s.rooms.clear();
    }

    pub fn join_room(&mut self, player_id: PlayerId, room: &str) {
        self.inner.join_room(player_id, room);
    }

    pub fn leave_room(&mut self, player_id: PlayerId, room: &str) {
        self.inner.leave_room(player_id, room);
    }

    /// Registers a handler on the default `"/"` namespace.
    pub fn on<F>(&mut self, event: &str, handler: F)
    where
        F: FnMut(&mut SocketContext, &str) + 'static,
    {
        self.on_ns("/", event, handler);
    }

    /// Registers a handler on a specific namespace (e.g. `"/chat"`).
    pub fn on_ns<F>(&mut self, namespace: &str, event: &str, handler: F)
    where
        F: FnMut(&mut SocketContext, &str) + 'static,
    {
        self.handlers.insert(
            (namespace.to_string(), event.to_string()),
            Box::new(handler),
        );
    }

    pub fn of(&mut self, namespace: &str) -> NamespaceEmitter<'_> {
        NamespaceEmitter {
            server: self,
            namespace: namespace.to_string(),
        }
    }

    pub fn to(&mut self, room: &str) -> RoomEmitter<'_> {
        RoomEmitter {
            server: self,
            namespace: "/".to_string(),
            room: room.to_string(),
        }
    }

    /// Broadcasts an event to all connected clients on `"/"`.
    pub fn emit(&mut self, event: &str, payload: &str) {
        self.inner.queue_frame(
            OutboundTarget::All,
            "/",
            event,
            payload,
            None,
            false,
        );
    }

    /// Sends an event to a single player on `"/"`.
    pub fn emit_to(&mut self, player_id: PlayerId, event: &str, payload: &str) {
        self.inner.queue_frame(
            OutboundTarget::Player(player_id),
            "/",
            event,
            payload,
            None,
            false,
        );
    }

    /// Publishes an unreliable latest-state snapshot to `CustomNetTables`.
    pub fn emit_state(&mut self, key: &str, payload: &str) {
        self.inner
            .queue_frame(OutboundTarget::All, "/", key, payload, None, true);
    }

    /// Sends an event with an ack callback invoked when `push_ack` receives matching `ack_id`.
    pub fn emit_with_ack<F>(&mut self, player_id: PlayerId, event: &str, payload: &str, on_ack: F) -> u32
    where
        F: FnMut(PlayerId, &str) + 'static,
    {
        let ack_id = self.inner.next_ack_id;
        self.inner.next_ack_id = self.inner.next_ack_id.wrapping_add(1).max(1);
        self.inner.pending_acks.insert(ack_id, Box::new(on_ack));
        self.inner.queue_frame(
            OutboundTarget::Player(player_id),
            "/",
            event,
            payload,
            Some(ack_id),
            false,
        );
        ack_id
    }

    /// Enqueues an incoming event from Panorama / Lua (`CustomGameEventManager` listener).
    pub fn push_incoming(&mut self, player_id: PlayerId, namespace: &str, event: &str, payload: &str) {
        self.ingress.push_back(InboundFrame {
            player_id,
            namespace: namespace.to_string(),
            event: event.to_string(),
            payload: payload.to_string(),
            ack_id: None,
        });
    }

    /// Enqueues an acknowledgement response from a client.
    pub fn push_ack(&mut self, player_id: PlayerId, ack_id: u32, payload: &str) {
        self.ingress.push_back(InboundFrame {
            player_id,
            namespace: String::new(),
            event: String::new(),
            payload: payload.to_string(),
            ack_id: Some(ack_id),
        });
    }

    /// Processes all queued incoming events & acks, then flushes outgoing frames to Source 2.
    pub fn tick_and_flush(&mut self, net_table_name: &'static str) {
        while let Some(frame) = self.ingress.pop_front() {
            if let Some(ack_id) = frame.ack_id {
                if let Some(mut cb) = self.inner.pending_acks.remove(&ack_id) {
                    cb(frame.player_id, &frame.payload);
                }
                continue;
            }
            if !self.inner.sessions[frame.player_id.0 as usize].connected {
                continue;
            }
            let key = (frame.namespace.clone(), frame.event);
            if let Some(handler) = self.handlers.get_mut(&key) {
                let mut ctx = SocketContext {
                    player_id: frame.player_id,
                    namespace: frame.namespace,
                    server: &mut self.inner,
                };
                handler(&mut ctx, &frame.payload);
            }
        }

        self.flush_to_source2(net_table_name);
    }

    /// Flushes queued outbound frames to `CustomNetTables` and `CustomGameEventManager`.
    pub fn flush_to_source2(&mut self, net_table_name: &'static str) {
        let net_table = MatchNetTable::new(net_table_name);
        let cgem = game::global("CustomGameEventManager");
        let pr = game::global("PlayerResource");

        while let Some(frame) = self.inner.egress.pop_front() {
            if frame.unreliable_net_table {
                net_table.set_str(&frame.event, &frame.payload);
                continue;
            }
            if !cgem.is_valid() {
                continue;
            }

            let tbl = LuaTable::new();
            tbl.set_str("ns", &frame.namespace);
            tbl.set_str("event", &frame.event);
            tbl.set_str("payload", &frame.payload);
            if let Some(ack_id) = frame.ack_id {
                tbl.set_int("ack_id", ack_id as i32);
            }

            match frame.target {
                OutboundTarget::All => {
                    cgem.send_server_to_all_clients(&frame.event, tbl.as_entity());
                }
                OutboundTarget::Player(pid) => {
                    if pr.is_valid() {
                        let p = pr.get_player(pid.as_i32());
                        if p.is_valid() {
                            cgem.send_server_to_player(p, &frame.event, tbl.as_entity());
                        }
                    }
                }
                OutboundTarget::Except(excluded) => {
                    if pr.is_valid() {
                        for i in 0..MAX_PLAYERS {
                            if i == excluded.0 as usize || !self.inner.sessions[i].connected {
                                continue;
                            }
                            let p = pr.get_player(i as i32);
                            if p.is_valid() {
                                cgem.send_server_to_player(p, &frame.event, tbl.as_entity());
                            }
                        }
                    }
                }
                OutboundTarget::Room(ref room) => {
                    if pr.is_valid() {
                        for i in 0..MAX_PLAYERS {
                            let s = &self.inner.sessions[i];
                            if !s.connected || !s.rooms.iter().any(|r| r == room) {
                                continue;
                            }
                            let p = pr.get_player(i as i32);
                            if p.is_valid() {
                                cgem.send_server_to_player(p, &frame.event, tbl.as_entity());
                            }
                        }
                    }
                }
            }
        }
    }
}

pub struct SingleThreadSocketIo(RefCell<SocketIoServer>);
unsafe impl Sync for SingleThreadSocketIo {}

pub static SOCKET_IO: SingleThreadSocketIo = SingleThreadSocketIo(RefCell::new(SocketIoServer::new()));

pub fn with_socket_io<R, F: FnOnce(&mut SocketIoServer) -> R>(f: F) -> R {
    let mut guard = SOCKET_IO.0.borrow_mut();
    f(&mut guard)
}
