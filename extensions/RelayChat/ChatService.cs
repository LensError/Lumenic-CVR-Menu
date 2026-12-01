using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.WebSockets;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using ABI_RC.Core.Networking;
using ABI_RC.Core.Networking.IO.Social;
using ABI_RC.Core.Savior;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;

namespace RelayChat
{
    internal sealed class OnlinePeer
    {
        public string UserHash;
        public string Name;
        public string PubKey;
        public string AcceptFrom;
        public bool IsFriend;
        public bool IsBlocked;
    }

    internal sealed class IncomingChatRequest
    {
        public string ReqId;
        public string FromHash;
        public string FromName;
        public string RoomTitle;
        public bool IsGroup;
        public byte[] RoomKey;
        public DateTime ReceivedUtc;
    }

    internal sealed class ChatMessageItem
    {
        public string Sender;
        public string Text;
        public string TimeLabel;
        public bool IsSelf;
        public bool IsSystem;
    }

    internal sealed class RoomSnapshot
    {
        public string RoomId;
        public string Title;
        public string SafetyCode;
        public string RoomCode;
        public bool IsPublic;
        public bool IsGroup;
        public bool IsConnected;
        public int PeerCount;
        public int UnreadCount;
        public List<ChatMessageItem> Messages;
    }

    internal sealed class ChatServiceSnapshot
    {
        public bool PresenceConnected;
        public string ConnectionStatus;
        public string LocalDisplayName;
        public string LocalUserHash;
        public string ActiveRoomId;
        public List<RoomSnapshot> Rooms;
        public List<OnlinePeer> OnlinePeers;
        public List<IncomingChatRequest> IncomingRequests;
        public int TotalBadgeCount;
        public int PrivateUnreadCount;
        public int PublicUnreadCount;
        public int BlockedCount;
    }

    internal sealed class ChatService : IDisposable
    {
        private const int MaxMessagesPerRoom = 120;
        private const int MaxPendingRequests = 20;
        private const int MaxSeenMessageIds = 256;
        private const long MaxClockSkewMs = 10 * 60 * 1000;
        private const int PresenceMaxReceiveBytes = 524288;
        private static readonly long PongTimeoutTicks = TimeSpan.FromSeconds(65).Ticks;

        private sealed class WireMessage
        {
            [JsonProperty("id")] public string MsgId;
            [JsonProperty("s")] public string Sender;
            [JsonProperty("u")] public string SenderHash;
            [JsonProperty("t")] public string Text;
            [JsonProperty("ts")] public long TimestampMs;
        }

        private sealed class WireInvite
        {
            [JsonProperty("k")] public string RoomKeyCode;
            [JsonProperty("n")] public string RoomTitle;
            [JsonProperty("g")] public int IsGroup;
        }

        private sealed class OutgoingRequestMeta
        {
            public string RoomId;
            public string TargetName;
        }

        private sealed class RoomSession : IDisposable
        {
            public string RoomId;
            public byte[] RoomKey;
            public string RoomCode;
            public string SafetyCode;
            public string Title;
            public bool IsPublic;
            public bool IsGroup;
            public volatile bool IsConnected;
            public bool LoopStarted;
            public int PeerCount;
            public int UnreadCount;
            public readonly List<ChatMessageItem> Messages = new List<ChatMessageItem>();
            public readonly Queue<string> PendingOutbound = new Queue<string>();
            public readonly HashSet<string> SeenMessageIds = new HashSet<string>(StringComparer.Ordinal);
            public readonly Queue<string> SeenMessageOrder = new Queue<string>();
            public readonly SemaphoreSlim SendLock = new SemaphoreSlim(1, 1);
            public CancellationTokenSource Cts = new CancellationTokenSource();
            public volatile ClientWebSocket Socket;
            private int _resourcesDisposed;

            public void CancelAndWipe()
            {
                try { Cts.Cancel(); } catch { }
                PendingOutbound.Clear();
                SeenMessageIds.Clear();
                SeenMessageOrder.Clear();
                if (RoomKey != null)
                {
                    Array.Clear(RoomKey, 0, RoomKey.Length);
                    RoomKey = null;
                }
                Messages.Clear();
            }

            public void DisposeResources()
            {
                if (Interlocked.Exchange(ref _resourcesDisposed, 1) != 0)
                    return;
                try { Cts.Dispose(); } catch { }
                try { SendLock.Dispose(); } catch { }
            }

            public void Dispose()
            {
                CancelAndWipe();
                if (!LoopStarted)
                    DisposeResources();
            }
        }

        private readonly object _sync = new object();
        private readonly SessionRsaIdentity _rsa = new SessionRsaIdentity();
        private readonly HashSet<string> _friendHashes = new HashSet<string>(StringComparer.Ordinal);
        private readonly HashSet<string> _blockedHashes = new HashSet<string>(StringComparer.Ordinal);
        private readonly Dictionary<string, RoomSession> _rooms = new Dictionary<string, RoomSession>(StringComparer.Ordinal);
        private readonly List<string> _roomOrder = new List<string>();
        private readonly List<OnlinePeer> _onlinePeers = new List<OnlinePeer>();
        private readonly List<IncomingChatRequest> _incomingRequests = new List<IncomingChatRequest>();
        private readonly Dictionary<string, OutgoingRequestMeta> _outgoingRequests = new Dictionary<string, OutgoingRequestMeta>(StringComparer.Ordinal);
        private readonly Queue<string> _outgoingRequestOrder = new Queue<string>();
        private readonly SemaphoreSlim _presenceSendLock = new SemaphoreSlim(1, 1);

        private CancellationTokenSource _serviceCts;
        private ClientWebSocket _presenceWs;
        private volatile bool _presenceConnected;
        private volatile bool _sessionInUseError;
        private string _connectionStatus = "Not configured";
        private string _localUserId;
        private string _localUserHash;
        private string _localCvrUsername = "Player";
        private string _activeRoomId;
        private bool _qmChatVisible;
        private bool _mmChatVisible;
        private string _runningRelayUrl;
        private bool _disposed;

        public event Action OnStateChanged;
        public event Action<string, float> OnToastRequested;
        public event Action<string, string, string, float> OnHudNotificationRequested;
        public event Action<NotificationSoundKind> OnSoundRequested;

        public ChatService()
        {
            _localUserId = Guid.NewGuid().ToString("N");
            _localUserHash = RoomCrypto.DeriveUserHash(_localUserId);
            LoadBlockedHashesFromSettings();
            Settings.OnSettingsChanged += HandleSettingsChanged;
        }

        private void LoadBlockedHashesFromSettings()
        {
            string raw = Settings.BlockedHashesRaw;
            lock (_sync)
            {
                _blockedHashes.Clear();
                if (!string.IsNullOrWhiteSpace(raw))
                {
                    foreach (string part in raw.Split(','))
                    {
                        string h = part.Trim();
                        if (!string.IsNullOrEmpty(h))
                            _blockedHashes.Add(h);
                    }
                }
            }
        }

        public bool ToggleBlockUser(string userHash)
        {
            if (string.IsNullOrWhiteSpace(userHash))
                return false;

            bool nowBlocked;
            string csv;
            lock (_sync)
            {
                if (_blockedHashes.Contains(userHash))
                {
                    _blockedHashes.Remove(userHash);
                    nowBlocked = false;
                }
                else
                {
                    _blockedHashes.Add(userHash);
                    nowBlocked = true;
                    _incomingRequests.RemoveAll(r => r.FromHash == userHash);
                }
                csv = string.Join(",", _blockedHashes);
            }

            Settings.SetBlockedHashesRaw(csv);
            return nowBlocked;
        }

        public void ClearBlockedUsers()
        {
            lock (_sync)
            {
                _blockedHashes.Clear();
            }
            Settings.SetBlockedHashesRaw(string.Empty);
        }

        /// <summary>
        /// Must be called on Unity main thread to read CVR identity and friend list safely.
        /// </summary>
        public void RefreshCvrIdentity()
        {
            string cvrId = !string.IsNullOrEmpty(AuthManager.UserId)
                ? AuthManager.UserId
                : MetaPort.Instance != null ? MetaPort.Instance.ownerId : null;

            string cvrName = !string.IsNullOrEmpty(AuthManager.Username)
                ? AuthManager.Username
                : null;

            var friendList = new List<Friend_t>();
            try
            {
                Friends.UpdateFriendsList(in friendList);
            }
            catch
            {
                // Friends list may not be initialized yet
            }

            bool identityChanged = false;
            lock (_sync)
            {
                if (!string.IsNullOrWhiteSpace(cvrId) && cvrId != _localUserId)
                {
                    _localUserId = cvrId;
                    _localUserHash = RoomCrypto.DeriveUserHash(cvrId);
                    identityChanged = true;
                }

                if (!string.IsNullOrWhiteSpace(cvrName) && cvrName != _localCvrUsername)
                {
                    _localCvrUsername = cvrName;
                    identityChanged = true;
                }

                _friendHashes.Clear();
                foreach (Friend_t f in friendList)
                {
                    if (!string.IsNullOrWhiteSpace(f.UserId))
                        _friendHashes.Add(RoomCrypto.DeriveUserHash(f.UserId));
                }

                foreach (OnlinePeer peer in _onlinePeers)
                {
                    peer.IsFriend = _friendHashes.Contains(peer.UserHash);
                }
            }

            if (identityChanged && _presenceConnected)
            {
                _ = SendPresenceHelloAsync();
            }

            NotifyStateChanged();
        }

        public void StartIfConfigured()
        {
            if (_disposed)
                return;

            if (!Settings.HasCompletedSetup)
            {
                lock (_sync)
                {
                    _connectionStatus = "Complete setup to connect";
                }
                NotifyStateChanged();
                return;
            }

            string relayUrl = Settings.RelayUrl;
            if (!Settings.IsValidRelayUrl(relayUrl))
            {
                StopConnections("Set your Cloudflare Worker URL in Settings");
                return;
            }

            bool needRestart;
            lock (_sync)
            {
                needRestart = _serviceCts == null || !string.Equals(_runningRelayUrl, relayUrl, StringComparison.OrdinalIgnoreCase);
            }

            if (needRestart)
            {
                StopConnections("Connecting...");
                lock (_sync)
                {
                    _runningRelayUrl = relayUrl;
                    _serviceCts = new CancellationTokenSource();
                    _connectionStatus = "Connecting...";
                }

                CancellationToken ct = _serviceCts.Token;
                _ = Task.Run(() => PresenceLoopAsync(relayUrl, ct), ct);
            }

            SyncPublicRoom();
            NotifyStateChanged();
        }

        public void SetChatViewVisible(bool isMainMenu, bool visible)
        {
            lock (_sync)
            {
                if (isMainMenu)
                    _mmChatVisible = visible;
                else
                    _qmChatVisible = visible;
            }
        }

        public void ClearRoomUnreadSilent(string roomId)
        {
            lock (_sync)
            {
                if (!string.IsNullOrEmpty(roomId) && _rooms.TryGetValue(roomId, out RoomSession room))
                {
                    room.UnreadCount = 0;
                }
            }
        }

        public void SelectRoom(string roomId)
        {
            lock (_sync)
            {
                if (string.IsNullOrEmpty(roomId) || !_rooms.ContainsKey(roomId))
                    return;

                _activeRoomId = roomId;
                _rooms[roomId].UnreadCount = 0;
            }

            NotifyStateChanged();
        }

        public (int TotalBadgeCount, int PrivateUnreadCount, int PublicUnreadCount) GetUnreadCounts()
        {
            lock (_sync)
            {
                int privateUnread = _incomingRequests.Count;
                int publicUnread = 0;
                int totalUnread = _incomingRequests.Count;
                foreach (string id in _roomOrder)
                {
                    if (!_rooms.TryGetValue(id, out RoomSession r))
                        continue;
                    if (r.IsPublic)
                        publicUnread += r.UnreadCount;
                    else
                        privateUnread += r.UnreadCount;
                    if (!r.IsPublic || Settings.PublicNotifications)
                        totalUnread += r.UnreadCount;
                }
                return (totalUnread, privateUnread, publicUnread);
            }
        }

        public int GetBlockedCount()
        {
            lock (_sync)
                return _blockedHashes.Count;
        }

        public bool CanSendToRoom(string roomId)
        {
            lock (_sync)
            {
                if (!_rooms.TryGetValue(roomId, out RoomSession r))
                    return true;
                return r.IsPublic || r.PeerCount > 1;
            }
        }

        public ChatServiceSnapshot GetSnapshot()
        {
            lock (_sync)
            {
                int privateUnread = _incomingRequests.Count;
                int publicUnread = 0;
                int totalUnread = _incomingRequests.Count;
                var rooms = new List<RoomSnapshot>(_roomOrder.Count);
                foreach (string id in _roomOrder)
                {
                    if (!_rooms.TryGetValue(id, out RoomSession r))
                        continue;

                    if (r.IsPublic)
                        publicUnread += r.UnreadCount;
                    else
                        privateUnread += r.UnreadCount;

                    if (!r.IsPublic || Settings.PublicNotifications)
                        totalUnread += r.UnreadCount;

                    rooms.Add(new RoomSnapshot
                    {
                        RoomId = r.RoomId,
                        Title = r.Title,
                        SafetyCode = r.SafetyCode,
                        RoomCode = r.IsPublic ? string.Empty : r.RoomCode,
                        IsPublic = r.IsPublic,
                        IsGroup = r.IsGroup,
                        IsConnected = r.IsConnected,
                        PeerCount = r.PeerCount,
                        UnreadCount = r.UnreadCount,
                        Messages = new List<ChatMessageItem>(r.Messages)
                    });
                }

                var peers = _onlinePeers
                    .OrderByDescending(p => p.IsFriend)
                    .ThenBy(p => p.Name, StringComparer.OrdinalIgnoreCase)
                    .Select(p => new OnlinePeer
                    {
                        UserHash = p.UserHash,
                        Name = p.Name,
                        PubKey = p.PubKey,
                        AcceptFrom = p.AcceptFrom,
                        IsFriend = p.IsFriend,
                        IsBlocked = _blockedHashes.Contains(p.UserHash)
                    })
                    .ToList();

                var reqs = _incomingRequests
                    .Select(r => new IncomingChatRequest
                    {
                        ReqId = r.ReqId,
                        FromHash = r.FromHash,
                        FromName = r.FromName,
                        RoomTitle = r.RoomTitle,
                        IsGroup = r.IsGroup,
                        ReceivedUtc = r.ReceivedUtc
                    })
                    .ToList();

                return new ChatServiceSnapshot
                {
                    PresenceConnected = _presenceConnected,
                    ConnectionStatus = _connectionStatus,
                    LocalDisplayName = GetDisplayNameLocked(),
                    LocalUserHash = _localUserHash,
                    ActiveRoomId = _activeRoomId,
                    Rooms = rooms,
                    OnlinePeers = peers,
                    IncomingRequests = reqs,
                    TotalBadgeCount = totalUnread,
                    PrivateUnreadCount = privateUnread,
                    PublicUnreadCount = publicUnread,
                    BlockedCount = _blockedHashes.Count
                };
            }
        }

        public string CreatePrivateRoom(string title, bool isGroup)
        {
            if (!EnsureReadyForRooms())
                return null;

            byte[] key = RoomCrypto.GenerateRoomKey();
            string cleanTitle = string.IsNullOrWhiteSpace(title)
                ? (isGroup ? "Group Chat" : "Private Room")
                : title.Trim();
            if (cleanTitle.Length > 28)
                cleanTitle = cleanTitle.Substring(0, 28);

            string roomId = JoinOrCreateRoom(key, cleanTitle, isPublic: false, isGroup: isGroup, select: true);
            AddSystemMessage(roomId, "Private room created. Share the room code or invite someone.");
            return roomId;
        }

        public bool TryJoinByRoomCode(string roomCode, string optionalTitle, out string error)
        {
            error = null;
            if (!EnsureReadyForRooms())
            {
                error = "Configure a valid Relay URL first.";
                return false;
            }

            if (!RoomCrypto.TryDecodeRoomKey(roomCode, out byte[] key))
            {
                error = "Invalid room code.";
                return false;
            }

            string title = string.IsNullOrWhiteSpace(optionalTitle) ? "Private Room" : optionalTitle.Trim();
            if (title.Length > 28)
                title = title.Substring(0, 28);

            string roomId = JoinOrCreateRoom(key, title, isPublic: false, isGroup: true, select: true);
            AddSystemMessage(roomId, "You joined the room. Messages disappear when everyone leaves.");
            return true;
        }

        public bool SendChatRequestToPeer(string targetUserHash, string existingRoomId, out string error)
        {
            error = null;
            if (!_presenceConnected)
            {
                error = "Not connected to relay.";
                return false;
            }

            OnlinePeer target;
            RoomSession room;
            string senderName;
            string roomId;

            lock (_sync)
            {
                target = _onlinePeers.FirstOrDefault(p => p.UserHash == targetUserHash);
                if (target == null)
                {
                    error = "User is no longer online.";
                    return false;
                }

                if (target.AcceptFrom == "none")
                {
                    error = $"{target.Name} is not accepting chat requests.";
                    return false;
                }

                if (target.AcceptFrom == "friends" && !target.IsFriend)
                {
                    error = $"{target.Name} only accepts chat requests from CVR friends.";
                    return false;
                }

                senderName = GetDisplayNameLocked();
            }

            bool isGroupInvite;
            string inviteTitle;
            string roomKeyCode;
            byte[] freshKey = null;

            if (!string.IsNullOrEmpty(existingRoomId))
            {
                lock (_sync)
                {
                    if (!_rooms.TryGetValue(existingRoomId, out room) || room.IsPublic)
                    {
                        error = "Cannot invite to this room.";
                        return false;
                    }
                    isGroupInvite = true;
                    inviteTitle = room.Title;
                    roomKeyCode = room.RoomCode;
                    roomId = room.RoomId;
                }
            }
            else
            {
                freshKey = RoomCrypto.GenerateRoomKey();
                roomKeyCode = RoomCrypto.EncodeRoomKey(freshKey);
                isGroupInvite = false;
                inviteTitle = senderName;
                roomId = null;
            }

            string inviteJson = JsonConvert.SerializeObject(new WireInvite
            {
                RoomKeyCode = roomKeyCode,
                RoomTitle = inviteTitle,
                IsGroup = isGroupInvite ? 1 : 0
            });

            if (!SessionRsaIdentity.TryEncryptForPeer(target.PubKey, inviteJson, out string encryptedBlob))
            {
                if (freshKey != null)
                    Array.Clear(freshKey, 0, freshKey.Length);
                error = "Failed to encrypt invite for peer.";
                return false;
            }

            if (freshKey != null)
            {
                roomId = JoinOrCreateRoom(freshKey, target.Name, isPublic: false, isGroup: false, select: true);
                AddSystemMessage(roomId, $"Chat request sent to {target.Name}. Waiting for them to accept.");
            }
            else
            {
                lock (_sync)
                {
                    if (_rooms.TryGetValue(roomId, out RoomSession existing))
                        existing.IsGroup = true;
                }
                AddSystemMessage(roomId, $"Group invite sent to {target.Name}.");
            }

            string reqId = Guid.NewGuid().ToString("N").Substring(0, 16);
            lock (_sync)
            {
                while (_outgoingRequests.Count >= 32 && _outgoingRequestOrder.Count > 0)
                {
                    string oldest = _outgoingRequestOrder.Dequeue();
                    _outgoingRequests.Remove(oldest);
                }

                _outgoingRequests[reqId] = new OutgoingRequestMeta
                {
                    RoomId = roomId,
                    TargetName = target.Name
                };
                _outgoingRequestOrder.Enqueue(reqId);
            }

            string packet = JsonConvert.SerializeObject(new
            {
                t = "req",
                to = target.UserHash,
                reqId,
                blob = encryptedBlob
            });

            _ = SendPresenceRawAsync(packet);
            NotifyStateChanged();
            return true;
        }

        public bool AcceptRequest(string reqId)
        {
            IncomingChatRequest req = null;
            lock (_sync)
            {
                int idx = _incomingRequests.FindIndex(r => r.ReqId == reqId);
                if (idx >= 0)
                {
                    req = _incomingRequests[idx];
                    _incomingRequests.RemoveAt(idx);
                }
            }

            if (req == null || req.RoomKey == null)
                return false;

            string title = !string.IsNullOrWhiteSpace(req.RoomTitle) ? req.RoomTitle : req.FromName;
            string roomId = JoinOrCreateRoom(req.RoomKey, title, isPublic: false, isGroup: req.IsGroup, select: true);
            AddSystemMessage(roomId, $"You accepted {(req.IsGroup ? "a group invite" : "a chat request")} from {req.FromName}.");

            string resPacket = JsonConvert.SerializeObject(new
            {
                t = "req_res",
                to = req.FromHash,
                reqId = req.ReqId,
                accepted = true
            });
            _ = SendPresenceRawAsync(resPacket);
            NotifyStateChanged();
            return true;
        }

        public void DeclineRequest(string reqId)
        {
            IncomingChatRequest req = null;
            lock (_sync)
            {
                int idx = _incomingRequests.FindIndex(r => r.ReqId == reqId);
                if (idx >= 0)
                {
                    req = _incomingRequests[idx];
                    _incomingRequests.RemoveAt(idx);
                }
            }

            if (req == null)
                return;

            if (req.RoomKey != null)
                Array.Clear(req.RoomKey, 0, req.RoomKey.Length);

            string resPacket = JsonConvert.SerializeObject(new
            {
                t = "req_res",
                to = req.FromHash,
                reqId = req.ReqId,
                accepted = false
            });
            _ = SendPresenceRawAsync(resPacket);
            NotifyStateChanged();
        }

        public void LeaveRoom(string roomId)
        {
            RoomSession removed = null;
            lock (_sync)
            {
                if (string.IsNullOrEmpty(roomId) || !_rooms.TryGetValue(roomId, out removed))
                    return;

                _rooms.Remove(roomId);
                _roomOrder.Remove(roomId);

                if (_activeRoomId == roomId)
                    _activeRoomId = _roomOrder.Count > 0 ? _roomOrder[0] : null;
            }

            removed?.Dispose();
            NotifyStateChanged();
        }

        public void ClearRoomMessages(string roomId)
        {
            lock (_sync)
            {
                if (!string.IsNullOrEmpty(roomId) && _rooms.TryGetValue(roomId, out RoomSession room))
                {
                    room.Messages.Clear();
                }
            }
            NotifyStateChanged();
        }

        public void SendMessage(string roomId, string text)
        {
            if (string.IsNullOrWhiteSpace(roomId) || string.IsNullOrWhiteSpace(text))
                return;

            string cleaned = text.Trim();
            if (cleaned.Length > 500)
                cleaned = cleaned.Substring(0, 500);

            RoomSession room;
            string senderName;
            string cipherBlob;

            lock (_sync)
            {
                if (!_rooms.TryGetValue(roomId, out room) || room.RoomKey == null)
                    return;

                senderName = GetDisplayNameLocked();
                var payload = new WireMessage
                {
                    MsgId = Guid.NewGuid().ToString("N").Substring(0, 16),
                    Sender = senderName,
                    SenderHash = _localUserHash,
                    Text = cleaned,
                    TimestampMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds()
                };

                string json = JsonConvert.SerializeObject(payload);
                try
                {
                    cipherBlob = RoomCrypto.EncryptRoomPayload(room.RoomKey, room.RoomId, json, Settings.PadMessages);
                }
                catch
                {
                    return;
                }

                AppendMessageLocked(room, new ChatMessageItem
                {
                    Sender = senderName,
                    Text = cleaned,
                    TimeLabel = DateTime.Now.ToString("HH:mm"),
                    IsSelf = true,
                    IsSystem = false
                });
            }

            string frame = JsonConvert.SerializeObject(new { t = "msg", p = cipherBlob });
            ClientWebSocket ws = room.Socket;
            if (ws != null && ws.State == WebSocketState.Open)
            {
                _ = SendRoomRawAsync(room, frame);
            }
            else
            {
                lock (_sync)
                {
                    if (room.PendingOutbound.Count >= 16)
                        room.PendingOutbound.Dequeue();
                    room.PendingOutbound.Enqueue(frame);
                }
            }
            NotifyStateChanged();
        }

        private void HandleSettingsChanged()
        {
            if (_disposed)
                return;

            StartIfConfigured();
            if (_presenceConnected)
            {
                _ = SendPresenceHelloAsync();
            }
            NotifyStateChanged();
        }

        private void SyncPublicRoom()
        {
            string publicId = RoomCrypto.DeriveRoomId(RoomCrypto.PublicLoungeKey);
            bool shouldJoin = Settings.HasCompletedSetup && Settings.JoinPublicRoom && Settings.IsValidRelayUrl(Settings.RelayUrl);

            if (shouldJoin)
            {
                bool exists;
                lock (_sync)
                {
                    exists = _rooms.ContainsKey(publicId);
                }

                if (!exists)
                {
                    byte[] copy = (byte[])RoomCrypto.PublicLoungeKey.Clone();
                    JoinOrCreateRoom(copy, "Public Lounge", isPublic: true, isGroup: true, select: false);
                    AddSystemMessage(publicId, "You joined the Public Lounge. Messages can be seen by anyone in the lounge.");
                }
            }
            else
            {
                bool exists;
                lock (_sync)
                {
                    exists = _rooms.ContainsKey(publicId);
                }
                if (exists)
                    LeaveRoom(publicId);
            }
        }

        private bool EnsureReadyForRooms()
        {
            if (!Settings.HasCompletedSetup || !Settings.IsValidRelayUrl(Settings.RelayUrl))
                return false;
            StartIfConfigured();
            return true;
        }

        private string JoinOrCreateRoom(byte[] roomKey, string title, bool isPublic, bool isGroup, bool select)
        {
            string roomId = RoomCrypto.DeriveRoomId(roomKey);
            RoomSession session;
            bool startedNew = false;
            string relayUrl;

            lock (_sync)
            {
                relayUrl = _runningRelayUrl ?? Settings.RelayUrl;
                if (_rooms.TryGetValue(roomId, out session))
                {
                    if (select)
                    {
                        _activeRoomId = roomId;
                        session.UnreadCount = 0;
                    }
                    Array.Clear(roomKey, 0, roomKey.Length);
                }
                else
                {
                    session = new RoomSession
                    {
                        RoomId = roomId,
                        RoomKey = roomKey,
                        RoomCode = RoomCrypto.EncodeRoomKey(roomKey),
                        SafetyCode = isPublic ? "PUBLIC" : RoomCrypto.DeriveSafetyCode(roomKey),
                        Title = title,
                        IsPublic = isPublic,
                        IsGroup = isGroup,
                        PeerCount = 1
                    };

                    _rooms[roomId] = session;
                    if (isPublic)
                        _roomOrder.Add(roomId);
                    else
                        _roomOrder.Insert(0, roomId);

                    if (select || string.IsNullOrEmpty(_activeRoomId))
                        _activeRoomId = roomId;

                    startedNew = true;
                }
            }

            if (startedNew && Settings.IsValidRelayUrl(relayUrl))
            {
                session.LoopStarted = true;
                CancellationToken ct = session.Cts.Token;
                _ = Task.Run(() => RoomLoopAsync(session, relayUrl, ct), ct);
            }

            NotifyStateChanged();
            return roomId;
        }

        private void AddSystemMessage(string roomId, string text)
        {
            lock (_sync)
            {
                if (_rooms.TryGetValue(roomId, out RoomSession room))
                {
                    AppendMessageLocked(room, new ChatMessageItem
                    {
                        Sender = "System",
                        Text = text,
                        TimeLabel = DateTime.Now.ToString("HH:mm"),
                        IsSelf = false,
                        IsSystem = true
                    });
                }
            }
            NotifyStateChanged();
        }

        private static void AppendMessageLocked(RoomSession room, ChatMessageItem item)
        {
            room.Messages.Add(item);
            if (room.Messages.Count > MaxMessagesPerRoom)
            {
                room.Messages.RemoveRange(0, room.Messages.Count - MaxMessagesPerRoom);
            }
        }

        private string GetDisplayNameLocked()
        {
            string custom = Settings.DisplayNameOverride;
            if (!string.IsNullOrWhiteSpace(custom))
                return custom;
            return string.IsNullOrWhiteSpace(_localCvrUsername) ? "Player" : _localCvrUsername;
        }

        private async Task PresenceLoopAsync(string relayUrl, CancellationToken ct)
        {
            int backoffMs = 2000;
            while (!ct.IsCancellationRequested)
            {
                ClientWebSocket ws = null;
                CancellationTokenSource connCts = null;
                _sessionInUseError = false;
                try
                {
                    ws = new ClientWebSocket();
                    var uri = new Uri(relayUrl.TrimEnd('/') + "/ws/presence");
                    await ws.ConnectAsync(uri, ct).ConfigureAwait(false);

                    lock (_sync)
                    {
                        _presenceWs = ws;
                        _presenceConnected = true;
                        _connectionStatus = "Connected";
                    }

                    backoffMs = 2000;
                    await SendPresenceHelloAsync().ConfigureAwait(false);
                    NotifyStateChanged();

                    connCts = CancellationTokenSource.CreateLinkedTokenSource(ct);
                    long lastActivityTicks = DateTime.UtcNow.Ticks;
                    _ = Task.Run(() => PingLoopAsync(ws, _presenceSendLock, () => Interlocked.Read(ref lastActivityTicks), connCts), connCts.Token);

                    await ReceiveLoopAsync(
                        ws,
                        msg =>
                        {
                            Interlocked.Exchange(ref lastActivityTicks, DateTime.UtcNow.Ticks);
                            HandlePresenceMessage(msg);
                        },
                        PresenceMaxReceiveBytes,
                        connCts.Token).ConfigureAwait(false);
                }
                catch (OperationCanceledException) when (ct.IsCancellationRequested)
                {
                    break;
                }
                catch
                {
                    // Reconnect silently without logging sensitive state
                }
                finally
                {
                    try { connCts?.Cancel(); connCts?.Dispose(); } catch { }
                    lock (_sync)
                    {
                        if (_presenceWs == ws)
                        {
                            _presenceWs = null;
                            _presenceConnected = false;
                            _onlinePeers.Clear();
                            if (!ct.IsCancellationRequested && !_sessionInUseError)
                                _connectionStatus = "Reconnecting...";
                        }
                    }
                    SafeDisposeSocket(ws, _presenceSendLock);
                    NotifyStateChanged();
                }

                if (ct.IsCancellationRequested)
                    break;

                int delayMs = _sessionInUseError ? 15000 : backoffMs;
                try
                {
                    await Task.Delay(delayMs, ct).ConfigureAwait(false);
                }
                catch (OperationCanceledException)
                {
                    break;
                }
                backoffMs = Math.Min(backoffMs * 2, 15000);
            }
        }

        private async Task RoomLoopAsync(RoomSession session, string relayUrl, CancellationToken ct)
        {
            int backoffMs = 2000;
            try
            {
                while (!ct.IsCancellationRequested)
                {
                    ClientWebSocket ws = null;
                    CancellationTokenSource connCts = null;
                    try
                    {
                        ws = new ClientWebSocket();
                        var uri = new Uri(relayUrl.TrimEnd('/') + "/ws/room/" + session.RoomId);
                        await ws.ConnectAsync(uri, ct).ConfigureAwait(false);

                        session.Socket = ws;
                        session.IsConnected = true;
                        backoffMs = 2000;
                        NotifyStateChanged();

                        // Flush any messages queued while the room socket was connecting
                        List<string> queued = null;
                        lock (_sync)
                        {
                            if (session.PendingOutbound.Count > 0)
                            {
                                queued = new List<string>(session.PendingOutbound);
                                session.PendingOutbound.Clear();
                            }
                        }
                        if (queued != null)
                        {
                            foreach (string frame in queued)
                                await SendTextAsync(ws, session.SendLock, frame, ct).ConfigureAwait(false);
                        }

                        connCts = CancellationTokenSource.CreateLinkedTokenSource(ct);
                        long lastActivityTicks = DateTime.UtcNow.Ticks;
                        _ = Task.Run(() => PingLoopAsync(ws, session.SendLock, () => Interlocked.Read(ref lastActivityTicks), connCts), connCts.Token);

                        await ReceiveLoopAsync(
                            ws,
                            msg =>
                            {
                                Interlocked.Exchange(ref lastActivityTicks, DateTime.UtcNow.Ticks);
                                HandleRoomMessage(session, msg);
                            },
                            32768,
                            connCts.Token).ConfigureAwait(false);
                    }
                    catch (OperationCanceledException) when (ct.IsCancellationRequested)
                    {
                        break;
                    }
                    catch
                    {
                        // Retry with backoff
                    }
                    finally
                    {
                        try { connCts?.Cancel(); connCts?.Dispose(); } catch { }
                        session.IsConnected = false;
                        if (session.Socket == ws)
                            session.Socket = null;
                        SafeDisposeSocket(ws, session.SendLock);
                        NotifyStateChanged();
                    }

                    if (ct.IsCancellationRequested)
                        break;

                    try
                    {
                        await Task.Delay(backoffMs, ct).ConfigureAwait(false);
                    }
                    catch (OperationCanceledException)
                    {
                        break;
                    }
                    backoffMs = Math.Min(backoffMs * 2, 15000);
                }
            }
            finally
            {
                session.DisposeResources();
            }
        }

        private static async Task PingLoopAsync(
            ClientWebSocket ws,
            SemaphoreSlim sendLock,
            Func<long> getLastActivityTicks,
            CancellationTokenSource connCts)
        {
            CancellationToken ct = connCts.Token;
            while (!ct.IsCancellationRequested && ws.State == WebSocketState.Open)
            {
                try
                {
                    await Task.Delay(25000, ct).ConfigureAwait(false);
                    if (ws.State != WebSocketState.Open)
                        break;

                    if (DateTime.UtcNow.Ticks - getLastActivityTicks() > PongTimeoutTicks)
                    {
                        try { connCts.Cancel(); } catch { }
                        break;
                    }

                    await SendTextAsync(ws, sendLock, "{\"t\":\"ping\"}", ct).ConfigureAwait(false);
                }
                catch
                {
                    break;
                }
            }
        }

        private static void SafeDisposeSocket(ClientWebSocket ws, SemaphoreSlim sendLock)
        {
            if (ws == null)
                return;

            try { ws.Abort(); } catch { }

            bool locked = false;
            try
            {
                locked = sendLock.Wait(500);
            }
            catch
            {
                // Semaphore may already be disposed during shutdown
            }

            try
            {
                ws.Dispose();
            }
            catch
            {
            }
            finally
            {
                if (locked)
                {
                    try { sendLock.Release(); } catch { }
                }
            }
        }

        private static async Task ReceiveLoopAsync(ClientWebSocket ws, Action<string> onMessage, int maxBytes, CancellationToken ct)
        {
            byte[] buffer = new byte[4096];
            while (!ct.IsCancellationRequested && ws.State == WebSocketState.Open)
            {
                using (var ms = new MemoryStream())
                {
                    WebSocketReceiveResult result;
                    do
                    {
                        result = await ws.ReceiveAsync(new ArraySegment<byte>(buffer), ct).ConfigureAwait(false);
                        if (result.MessageType == WebSocketMessageType.Close)
                            return;

                        if (result.Count > 0)
                        {
                            if (ms.Length + result.Count > maxBytes)
                                return;
                            ms.Write(buffer, 0, result.Count);
                        }
                    }
                    while (!result.EndOfMessage);

                    if (result.MessageType == WebSocketMessageType.Text)
                    {
                        string text = Encoding.UTF8.GetString(ms.ToArray());
                        onMessage(text);
                    }
                }
            }
        }

        private void HandlePresenceMessage(string raw)
        {
            JObject obj;
            try
            {
                obj = JObject.Parse(raw);
            }
            catch
            {
                return;
            }

            string type = obj.Value<string>("t");
            if (type == "err")
            {
                string code = obj.Value<string>("code");
                if (code == "in_use")
                {
                    _sessionInUseError = true;
                    lock (_sync)
                    {
                        _connectionStatus = "Session active elsewhere";
                    }
                    OnToastRequested?.Invoke("[RelayChat] Session already active elsewhere; retrying...", 4f);
                    NotifyStateChanged();
                }
                return;
            }

            if (type == "peers")
            {
                var arr = obj["peers"] as JArray;
                if (arr == null)
                    return;

                lock (_sync)
                {
                    _onlinePeers.Clear();
                    foreach (JToken tok in arr)
                    {
                        string hash = tok.Value<string>("userHash");
                        if (string.IsNullOrEmpty(hash) || hash == _localUserHash)
                            continue;

                        _onlinePeers.Add(new OnlinePeer
                        {
                            UserHash = hash,
                            Name = tok.Value<string>("name") ?? "Player",
                            PubKey = tok.Value<string>("pubKey") ?? string.Empty,
                            AcceptFrom = tok.Value<string>("acceptFrom") ?? "friends",
                            IsFriend = _friendHashes.Contains(hash)
                        });
                    }
                }

                NotifyStateChanged();
                return;
            }

            if (type == "req")
            {
                string fromHash = obj.Value<string>("from");
                string fromName = obj.Value<string>("fromName") ?? "Player";
                string reqId = obj.Value<string>("reqId");
                string blob = obj.Value<string>("blob");

                if (string.IsNullOrEmpty(fromHash) || string.IsNullOrEmpty(reqId) || string.IsNullOrEmpty(blob))
                    return;

                ChatRequestPolicy policy = Settings.RequestPolicy;
                bool isFriend;
                bool isBlocked;
                lock (_sync)
                {
                    isFriend = _friendHashes.Contains(fromHash);
                    isBlocked = _blockedHashes.Contains(fromHash);
                }

                if (isBlocked || policy == ChatRequestPolicy.Nobody || (policy == ChatRequestPolicy.FriendsOnly && !isFriend))
                {
                    string reject = JsonConvert.SerializeObject(new
                    {
                        t = "req_res",
                        to = fromHash,
                        reqId,
                        accepted = false
                    });
                    _ = SendPresenceRawAsync(reject);
                    return;
                }

                if (!_rsa.TryDecrypt(blob, out string plainJson))
                    return;

                WireInvite invite;
                try
                {
                    invite = JsonConvert.DeserializeObject<WireInvite>(plainJson);
                }
                catch
                {
                    return;
                }

                if (invite == null || !RoomCrypto.TryDecodeRoomKey(invite.RoomKeyCode, out byte[] roomKey))
                    return;

                lock (_sync)
                {
                    if (_incomingRequests.Any(r => r.ReqId == reqId))
                    {
                        Array.Clear(roomKey, 0, roomKey.Length);
                        return;
                    }

                    if (_incomingRequests.Count >= MaxPendingRequests)
                    {
                        IncomingChatRequest dropped = _incomingRequests[0];
                        if (dropped.RoomKey != null)
                            Array.Clear(dropped.RoomKey, 0, dropped.RoomKey.Length);
                        _incomingRequests.RemoveAt(0);
                    }

                    _incomingRequests.Add(new IncomingChatRequest
                    {
                        ReqId = reqId,
                        FromHash = fromHash,
                        FromName = fromName,
                        RoomTitle = string.IsNullOrWhiteSpace(invite.RoomTitle) ? fromName : invite.RoomTitle.Trim(),
                        IsGroup = invite.IsGroup != 0,
                        RoomKey = roomKey,
                        ReceivedUtc = DateTime.UtcNow
                    });
                }

                if (Settings.PrivateNotifications)
                {
                    bool isGroup = invite.IsGroup != 0;
                    string kind = isGroup ? "Group Invite" : "Chat Request";
                    string roomLabel = string.IsNullOrWhiteSpace(invite.RoomTitle) ? fromName : invite.RoomTitle.Trim();
                    string body = isGroup ? $"{fromName} invited you to {roomLabel}" : $"{fromName} wants to start a private chat";
                    OnToastRequested?.Invoke($"[RelayChat] {kind} from {fromName}", 4f);
                    OnHudNotificationRequested?.Invoke("RelayChat", kind, body, 6f);
                }

                if (Settings.PrivateSound)
                {
                    OnSoundRequested?.Invoke(NotificationSoundKind.Invite);
                }

                NotifyStateChanged();
                return;
            }

            if (type == "req_res")
            {
                string reqId = obj.Value<string>("reqId");
                string fromName = obj.Value<string>("fromName");
                bool accepted = obj.Value<bool?>("accepted") ?? false;

                OutgoingRequestMeta meta = null;
                lock (_sync)
                {
                    if (!string.IsNullOrEmpty(reqId) && _outgoingRequests.TryGetValue(reqId, out meta))
                    {
                        _outgoingRequests.Remove(reqId);
                    }
                }

                if (meta != null)
                {
                    string who = !string.IsNullOrWhiteSpace(fromName) ? fromName : meta.TargetName;
                    string msg = accepted
                        ? $"{who} accepted your chat request."
                        : $"{who} declined or could not receive your chat request.";
                    AddSystemMessage(meta.RoomId, msg);

                    if (Settings.PrivateNotifications)
                    {
                        OnToastRequested?.Invoke($"[RelayChat] {msg}", 3f);
                        OnHudNotificationRequested?.Invoke("RelayChat", accepted ? "Chat Accepted" : "Chat Declined", msg, 4f);
                    }
                }
            }
        }

        private void HandleRoomMessage(RoomSession session, string raw)
        {
            JObject obj;
            try
            {
                obj = JObject.Parse(raw);
            }
            catch
            {
                return;
            }

            string type = obj.Value<string>("t");
            if (type == "peers")
            {
                int count = obj.Value<int?>("count") ?? 1;
                bool notifyLeave = false;
                string leaveMessage = string.Empty;
                lock (_sync)
                {
                    int previous = session.PeerCount;
                    int total = Math.Max(1, count);
                    session.PeerCount = total;
                    if (!session.IsPublic && previous > 1 && total < previous)
                    {
                        int remaining = Math.Max(0, total - 1);
                        leaveMessage = remaining == 0
                            ? "The other person left. No one else is in this chat."
                            : $"{remaining} {(remaining == 1 ? "person is" : "people are")} still in this chat.";
                        AppendMessageLocked(session, new ChatMessageItem
                        {
                            Sender = "System",
                            Text = leaveMessage,
                            TimeLabel = DateTime.Now.ToString("HH:mm"),
                            IsSelf = false,
                            IsSystem = true
                        });
                        notifyLeave = true;
                    }
                }
                if (notifyLeave && Settings.PrivateNotifications)
                {
                    OnToastRequested?.Invoke(leaveMessage, 4f);
                    OnHudNotificationRequested?.Invoke("RelayChat", "Someone left the chat", leaveMessage, 4f);
                }
                NotifyStateChanged();
                return;
            }

            if (type != "msg")
                return;

            string blob = obj.Value<string>("p");
            if (string.IsNullOrEmpty(blob))
                return;

            byte[] keySnapshot;
            lock (_sync)
            {
                if (session.RoomKey == null)
                    return;
                keySnapshot = (byte[])session.RoomKey.Clone();
            }

            string plainJson;
            try
            {
                if (!RoomCrypto.TryDecryptRoomPayload(keySnapshot, session.RoomId, blob, out plainJson))
                    return;
            }
            finally
            {
                Array.Clear(keySnapshot, 0, keySnapshot.Length);
            }

            WireMessage wire;
            try
            {
                wire = JsonConvert.DeserializeObject<WireMessage>(plainJson);
            }
            catch
            {
                return;
            }

            if (wire == null || string.IsNullOrWhiteSpace(wire.Text) || string.IsNullOrWhiteSpace(wire.SenderHash))
                return;

            if (wire.TimestampMs > 0)
            {
                long nowMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
                if (Math.Abs(nowMs - wire.TimestampMs) > MaxClockSkewMs)
                    return;
            }

            string sender = string.IsNullOrWhiteSpace(wire.Sender) ? "Peer" : wire.Sender.Trim();
            bool shouldToast = false;
            string roomTitle;

            lock (_sync)
            {
                if (_blockedHashes.Contains(wire.SenderHash))
                    return;

                if (!string.IsNullOrEmpty(wire.MsgId))
                {
                    if (!session.SeenMessageIds.Add(wire.MsgId))
                        return;
                    session.SeenMessageOrder.Enqueue(wire.MsgId);
                    while (session.SeenMessageOrder.Count > MaxSeenMessageIds)
                    {
                        session.SeenMessageIds.Remove(session.SeenMessageOrder.Dequeue());
                    }
                }

                AppendMessageLocked(session, new ChatMessageItem
                {
                    Sender = sender,
                    Text = wire.Text,
                    TimeLabel = DateTime.Now.ToString("HH:mm"),
                    IsSelf = false,
                    IsSystem = false
                });

                bool viewing = (_qmChatVisible || _mmChatVisible) && _activeRoomId == session.RoomId;
                if (!viewing)
                {
                    session.UnreadCount += 1;
                    shouldToast = session.IsPublic ? Settings.PublicNotifications : Settings.PrivateNotifications;
                    if (session.IsPublic ? Settings.PublicSound : Settings.PrivateSound)
                    {
                        OnSoundRequested?.Invoke(session.IsPublic
                            ? NotificationSoundKind.GlobalMessage
                            : NotificationSoundKind.PrivateMessage);
                    }
                }
                roomTitle = session.Title;
            }

            if (shouldToast)
            {
                string prefix = session.IsPublic ? "[Public]" : $"[{roomTitle}]";
                OnToastRequested?.Invoke($"{prefix} {sender}: {Truncate(wire.Text, 48)}", 3f);
                OnHudNotificationRequested?.Invoke("RelayChat", session.IsPublic ? "Public Lounge" : roomTitle, $"{sender}: {Truncate(wire.Text, 64)}", 4f);
            }

            NotifyStateChanged();
        }

        private async Task SendPresenceHelloAsync()
        {
            string packet;
            lock (_sync)
            {
                packet = JsonConvert.SerializeObject(new
                {
                    t = "hello",
                    userHash = _localUserHash,
                    name = GetDisplayNameLocked(),
                    pubKey = _rsa.PublicKeyBase64,
                    acceptFrom = Settings.PolicyToWireString(Settings.RequestPolicy)
                });
            }

            await SendPresenceRawAsync(packet).ConfigureAwait(false);
        }

        private async Task SendPresenceRawAsync(string json)
        {
            ClientWebSocket ws;
            CancellationToken ct;
            lock (_sync)
            {
                ws = _presenceWs;
                ct = _serviceCts != null ? _serviceCts.Token : CancellationToken.None;
            }

            if (ws == null || ws.State != WebSocketState.Open)
                return;

            try
            {
                await SendTextAsync(ws, _presenceSendLock, json, ct).ConfigureAwait(false);
            }
            catch
            {
                // Ignore transient send error; reconnect loop handles recovery
            }
        }

        private static async Task SendRoomRawAsync(RoomSession session, string json)
        {
            ClientWebSocket ws = session.Socket;
            if (ws == null || ws.State != WebSocketState.Open)
                return;

            try
            {
                await SendTextAsync(ws, session.SendLock, json, session.Cts.Token).ConfigureAwait(false);
            }
            catch
            {
                // Ignore transient send error
            }
        }

        private static async Task SendTextAsync(ClientWebSocket ws, SemaphoreSlim sendLock, string text, CancellationToken ct)
        {
            byte[] bytes = Encoding.UTF8.GetBytes(text);
            bool acquired = false;
            try
            {
                await sendLock.WaitAsync(ct).ConfigureAwait(false);
                acquired = true;
                if (ws.State == WebSocketState.Open)
                {
                    await ws.SendAsync(new ArraySegment<byte>(bytes), WebSocketMessageType.Text, true, ct).ConfigureAwait(false);
                }
            }
            catch (ObjectDisposedException)
            {
                // Ignore if socket or lock was disposed during shutdown
            }
            finally
            {
                if (acquired)
                {
                    try { sendLock.Release(); } catch { }
                }
            }
        }

        private void StopConnections(string status)
        {
            CancellationTokenSource oldCts;
            List<RoomSession> oldRooms;
            lock (_sync)
            {
                oldCts = _serviceCts;
                _serviceCts = null;
                _runningRelayUrl = null;
                _presenceConnected = false;
                _connectionStatus = status;
                _onlinePeers.Clear();

                oldRooms = new List<RoomSession>(_rooms.Values);
                _rooms.Clear();
                _roomOrder.Clear();
                _activeRoomId = null;
            }

            try { oldCts?.Cancel(); oldCts?.Dispose(); } catch { }
            foreach (RoomSession r in oldRooms)
                r.Dispose();
        }

        private void NotifyStateChanged()
        {
            OnStateChanged?.Invoke();
        }

        private static string Truncate(string s, int max)
        {
            if (string.IsNullOrEmpty(s) || s.Length <= max)
                return s;
            return s.Substring(0, max - 3) + "...";
        }

        public void Dispose()
        {
            if (_disposed)
                return;
            _disposed = true;

            Settings.OnSettingsChanged -= HandleSettingsChanged;
            StopConnections("Disconnected");

            lock (_sync)
            {
                foreach (IncomingChatRequest r in _incomingRequests)
                {
                    if (r.RoomKey != null)
                        Array.Clear(r.RoomKey, 0, r.RoomKey.Length);
                }
                _incomingRequests.Clear();
                _outgoingRequests.Clear();
                _outgoingRequestOrder.Clear();
            }

            try { _presenceSendLock.Dispose(); } catch { }
            _rsa.Dispose();
        }
    }
}
