use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::cell::RefCell;

use crate::game;
use crate::kv_store::MatchNetTable;
use crate::tables::LuaTable;

pub const MAX_PLAYERS: usize = 24;

/// Equivalent of `renet::ClientId` -> Dota 2 PlayerID (`0..23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u8);

impl PlayerId {
    #[inline]
    pub const fn from_i32(id: i32) -> Option<Self> {
        if id >= 0 && (id as usize) < MAX_PLAYERS {
            Some(Self(id as u8))
        } else {
            None
        }
    }

    #[inline]
    pub const fn as_i32(self) -> i32 {
        self.0 as i32
    }
}

/// Maps `renet::DefaultChannel` semantics onto Source 2 transports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// Latest-state snapshot overwrites previous value -> `CustomNetTables` (`MatchNetTable`).
    Unreliable,
    /// One-shot events -> `CustomGameEventManager` without sequence ordering.
    ReliableUnordered,
    /// Ordered UI/gameplay commands -> `CustomGameEventManager` + monotonic `seq: u32`.
    ReliableOrdered,
}

/// Equivalent of `renet::ServerEvent` for Dota 2 match lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchNetEvent {
    ClientConnected {
        player_id: PlayerId,
        steam_account_id: u32,
    },
    ClientDisconnected {
        player_id: PlayerId,
        reason: u8,
    },
    ClientReconnected {
        player_id: PlayerId,
    },
}

struct IncomingPacket {
    player_id: PlayerId,
    channel: Channel,
    seq: u32,
    payload: Vec<u8>,
}

/// Outgoing packet queued for batch dispatch at the end of a server tick.
pub struct OutgoingPacket {
    pub target: Option<PlayerId>,
    pub channel: Channel,
    pub key_or_event: &'static str,
    pub payload: Vec<u8>,
    pub seq: u32,
}

struct PlayerSession {
    connected: bool,
    steam_account_id: u32,
    last_in_seq: u32,
    out_seq: u32,
    inbox_unreliable: Option<Vec<u8>>,
    inbox_reliable: VecDeque<Vec<u8>>,
}

impl PlayerSession {
    const fn new() -> Self {
        Self {
            connected: false,
            steam_account_id: 0,
            last_in_seq: 0,
            out_seq: 0,
            inbox_unreliable: None,
            inbox_reliable: VecDeque::new(),
        }
    }
}

/// `renet::RenetServer`-style networking facade backed by Source 2 (`CustomNetTables` & `CustomGameEventManager`).
pub struct DotaNetServer {
    sessions: [PlayerSession; MAX_PLAYERS],
    events: VecDeque<MatchNetEvent>,
    raw_ingress: VecDeque<IncomingPacket>,
    egress: VecDeque<OutgoingPacket>,
}

impl DotaNetServer {
    pub const fn new() -> Self {
        const EMPTY_SESSION: PlayerSession = PlayerSession::new();
        Self {
            sessions: [EMPTY_SESSION; MAX_PLAYERS],
            events: VecDeque::new(),
            raw_ingress: VecDeque::new(),
            egress: VecDeque::new(),
        }
    }

    pub fn push_connection_event(&mut self, event: MatchNetEvent) {
        match event {
            MatchNetEvent::ClientConnected {
                player_id,
                steam_account_id,
            } => {
                let s = &mut self.sessions[player_id.0 as usize];
                s.connected = true;
                s.steam_account_id = steam_account_id;
                s.last_in_seq = 0;
                s.out_seq = 0;
            }
            MatchNetEvent::ClientDisconnected { player_id, .. } => {
                let s = &mut self.sessions[player_id.0 as usize];
                s.connected = false;
                s.inbox_unreliable = None;
                s.inbox_reliable.clear();
            }
            MatchNetEvent::ClientReconnected { player_id } => {
                self.sessions[player_id.0 as usize].connected = true;
            }
        }
        self.events.push_back(event);
    }

    /// Enqueues an incoming payload from a Dota 2 `CustomGameEventManager` listener.
    pub fn push_raw_ingress(
        &mut self,
        player_id: PlayerId,
        channel: Channel,
        seq: u32,
        payload: Vec<u8>,
    ) {
        self.raw_ingress.push_back(IncomingPacket {
            player_id,
            channel,
            seq,
            payload,
        });
    }

    /// Drains raw ingress into per-player channel inboxes (call at start of server tick).
    pub fn update(&mut self, _dt: f32) {
        while let Some(pkt) = self.raw_ingress.pop_front() {
            let session = &mut self.sessions[pkt.player_id.0 as usize];
            if !session.connected {
                continue;
            }

            match pkt.channel {
                Channel::Unreliable => {
                    session.inbox_unreliable = Some(pkt.payload);
                }
                Channel::ReliableUnordered => {
                    session.inbox_reliable.push_back(pkt.payload);
                }
                Channel::ReliableOrdered => {
                    if pkt.seq > session.last_in_seq {
                        session.last_in_seq = pkt.seq;
                        session.inbox_reliable.push_back(pkt.payload);
                    }
                }
            }
        }
    }

    pub fn get_event(&mut self) -> Option<MatchNetEvent> {
        self.events.pop_front()
    }

    pub fn receive_message(&mut self, player_id: PlayerId, channel: Channel) -> Option<Vec<u8>> {
        let session = &mut self.sessions[player_id.0 as usize];
        match channel {
            Channel::Unreliable => session.inbox_unreliable.take(),
            Channel::ReliableUnordered | Channel::ReliableOrdered => {
                session.inbox_reliable.pop_front()
            }
        }
    }

    pub fn send_message(
        &mut self,
        player_id: PlayerId,
        channel: Channel,
        key_or_event: &'static str,
        payload: Vec<u8>,
    ) {
        let session = &mut self.sessions[player_id.0 as usize];
        if !session.connected {
            return;
        }
        let seq = if channel == Channel::ReliableOrdered {
            session.out_seq = session.out_seq.wrapping_add(1);
            session.out_seq
        } else {
            0
        };
        self.egress.push_back(OutgoingPacket {
            target: Some(player_id),
            channel,
            key_or_event,
            payload,
            seq,
        });
    }

    pub fn broadcast_message(
        &mut self,
        channel: Channel,
        key_or_event: &'static str,
        payload: Vec<u8>,
    ) {
        self.egress.push_back(OutgoingPacket {
            target: None,
            channel,
            key_or_event,
            payload,
            seq: 0,
        });
    }

    pub fn flush_egress<F>(&mut self, mut ffi_dispatch: F)
    where
        F: FnMut(OutgoingPacket),
    {
        while let Some(pkt) = self.egress.pop_front() {
            ffi_dispatch(pkt);
        }
    }

    /// Dispatches all queued outgoing packets directly into Source 2 (`CustomNetTables` & `CustomGameEventManager`).
    pub fn flush_to_source2(&mut self, net_table_name: &'static str) {
        let net_table = MatchNetTable::new(net_table_name);
        let cgem = game::global("CustomGameEventManager");
        let pr = game::global("PlayerResource");

        self.flush_egress(|pkt| {
            let text = core::str::from_utf8(&pkt.payload).unwrap_or("");
            match pkt.channel {
                Channel::Unreliable => {
                    net_table.set_str(pkt.key_or_event, text);
                }
                Channel::ReliableUnordered | Channel::ReliableOrdered => {
                    if !cgem.is_valid() {
                        return;
                    }
                    let tbl = LuaTable::new();
                    tbl.set_str("payload", text);
                    if pkt.channel == Channel::ReliableOrdered {
                        tbl.set_int("seq", pkt.seq as i32);
                    }
                    if let Some(pid) = pkt.target {
                        if pr.is_valid() {
                            let player = pr.get_player(pid.as_i32());
                            if player.is_valid() {
                                cgem.send_server_to_player(
                                    player,
                                    pkt.key_or_event,
                                    tbl.as_entity(),
                                );
                            }
                        }
                    } else {
                        cgem.send_server_to_all_clients(pkt.key_or_event, tbl.as_entity());
                    }
                }
            }
        });
    }
}

pub struct SingleThreadNet(RefCell<DotaNetServer>);
unsafe impl Sync for SingleThreadNet {}

pub static NET_SERVER: SingleThreadNet = SingleThreadNet(RefCell::new(DotaNetServer::new()));

pub fn with_net_server<R, F: FnOnce(&mut DotaNetServer) -> R>(f: F) -> R {
    let mut guard = NET_SERVER.0.borrow_mut();
    f(&mut guard)
}
