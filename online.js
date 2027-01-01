(function () {
  const ICE = [{ urls: 'stun:stun.cloudflare.com:3478' }, { urls: 'stun:stun.l.google.com:19302' }];
  const ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
  const CODE = /^[A-HJ-NP-Z2-9]{6}$/;
  const MAX_QUEUE = 1024;
  const frames = [];
  const notes = [];
  let state = { phase: 'idle', role: -1, code: '', error: '' };
  let ws = null;
  let pc = null;
  let game = null;
  let lobby = null;
  let early = [];

  function signalUrl() {
    const local = new URLSearchParams(location.search).get('signal');
    if (local && /^wss?:\/\/(localhost|127\.0\.0\.1)(:\d+)?$/.test(local)) return local;
    const meta = document.querySelector('meta[name="ume-signal"]');
    const url = meta ? meta.content : '';
    return /^wss:\/\/[a-z0-9.-]+$/i.test(url) ? url : '';
  }

  function newCode() {
    return Array.from(crypto.getRandomValues(new Uint8Array(6)), (b) => ALPHABET[b % ALPHABET.length]).join('');
  }

  function teardown() {
    if (ws) { ws.onclose = null; ws.close(); }
    if (pc) pc.close();
    ws = pc = game = lobby = null;
    early = [];
    frames.length = 0;
    notes.length = 0;
  }

  function fail(reason) {
    teardown();
    state = { ...state, phase: 'error', error: String(reason || 'error').slice(0, 80) };
  }

  function signal(d) {
    if (ws && ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify({ t: 'signal', d }));
  }

  function opened() {
    if (game && lobby && game.readyState === 'open' && lobby.readyState === 'open' && state.phase !== 'open') {
      state.phase = 'open';
      if (ws) { ws.onclose = null; ws.close(); ws = null; }
    }
  }

  function wire(channel, sink) {
    channel.binaryType = 'arraybuffer';
    channel.onmessage = (e) => { if (sink.length < MAX_QUEUE) sink.push(e.data); };
    channel.onopen = opened;
    channel.onclose = () => { if (state.phase === 'open') state.phase = 'closed'; };
  }

  async function makePeer() {
    if (pc) pc.close();
    early = [];
    pc = new RTCPeerConnection({ iceServers: ICE });
    pc.onicecandidate = (e) => { if (e.candidate) signal({ ice: e.candidate.toJSON() }); };
    pc.onconnectionstatechange = () => { if (pc && pc.connectionState === 'failed') fail('ice'); };
    if (state.role !== 0) {
      pc.ondatachannel = (e) => {
        if (e.channel.label === 'game') wire((game = e.channel), frames);
        else wire((lobby = e.channel), notes);
      };
      return;
    }
    wire((game = pc.createDataChannel('game', { ordered: false, maxRetransmits: 0 })), frames);
    wire((lobby = pc.createDataChannel('lobby')), notes);
    await pc.setLocalDescription(await pc.createOffer());
    signal({ sdp: pc.localDescription.toJSON() });
  }

  async function onSignal(d) {
    if (!pc || !d) return;
    if (d.sdp) {
      await pc.setRemoteDescription(d.sdp);
      if (d.sdp.type === 'offer') {
        await pc.setLocalDescription(await pc.createAnswer());
        signal({ sdp: pc.localDescription.toJSON() });
      }
      for (const c of early.splice(0)) await pc.addIceCandidate(c);
    } else if (d.ice) {
      if (pc.remoteDescription) await pc.addIceCandidate(d.ice);
      else early.push(d.ice);
    }
  }

  async function onServer(e) {
    let m;
    try { m = JSON.parse(e.data); } catch { return; }
    if (m.t === 'hello') {
      state.role = m.role;
      state.phase = 'waiting';
    } else if (m.t === 'peer') {
      state.phase = 'connecting';
      await makePeer();
    } else if (m.t === 'signal') {
      await onSignal(m.d);
    } else if (m.t === 'left' && state.phase !== 'open') {
      if (pc) pc.close();
      pc = game = lobby = null;
      state.phase = 'waiting';
    }
  }

  function open(code) {
    teardown();
    const base = signalUrl();
    state = { phase: 'joining', role: -1, code, error: '' };
    if (!base) return fail('no-server');
    if (!('RTCPeerConnection' in window)) return fail('no-webrtc');
    ws = new WebSocket(`${base}/room/${code}`);
    ws.onmessage = (e) => onServer(e).catch((err) => fail(err && err.name));
    ws.onclose = (e) => fail(e.reason || 'server');
  }

  function roomLink() {
    return `${location.origin}${location.pathname}?sala=${state.code}`;
  }

  window.ume_online = {
    available: () => !!signalUrl() && 'RTCPeerConnection' in window,
    host() { open(newCode()); return state.code; },
    join(code) {
      const c = String(code || '').trim().toUpperCase();
      if (!CODE.test(c)) { fail('bad-code'); return false; }
      open(c);
      return true;
    },
    ask: () => window.prompt('Código da sala / Room code', '') || '',
    linkRoom() {
      const q = new URLSearchParams(location.search);
      const c = (q.get('sala') || '').toUpperCase();
      if (!q.has('sala')) return '';
      q.delete('sala');
      const rest = q.toString();
      history.replaceState(null, '', `${location.pathname}${rest ? `?${rest}` : ''}${location.hash}`);
      return CODE.test(c) ? c : '';
    },
    phase: () => state.phase,
    role: () => state.role,
    code: () => state.code,
    error: () => state.error,
    send(bytes) {
      if (game && game.readyState === 'open' && game.bufferedAmount < 65536) { try { game.send(bytes); } catch { } }
    },
    recv: () => frames.splice(0),
    post(text) {
      if (lobby && lobby.readyState === 'open') lobby.send(String(text));
    },
    inbox: () => notes.splice(0).filter((n) => typeof n === 'string'),
    share() {
      const url = roomLink();
      const copy = () => (navigator.clipboard ? navigator.clipboard.writeText(url).catch(() => window.prompt('', url)) : window.prompt('', url));
      if (navigator.share && matchMedia('(pointer: coarse)').matches) navigator.share({ title: 'Ultimate MUGEN online', url }).catch((e) => { if (e && e.name !== 'AbortError') copy(); });
      else copy();
    },
    close() { teardown(); state = { phase: 'idle', role: -1, code: '', error: '' }; },
  };
})();
