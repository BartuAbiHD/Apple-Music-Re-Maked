// src/bridge/script.js
(function () {
  if (window.__appleMusicInstalled) return;
  window.__appleMusicInstalled = true;

  let lastDevToken = null;
  let lastUserToken = null;
  let lastStorefront = null;
  let pendingConfig = null;
  let attachedListeners = false;
  let stateTimer = null;

  function emit(payload) {
    try {
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        window.ipc.postMessage(JSON.stringify(payload));
      }
    } catch (_) {}
  }

  function reportTokens(dev, user, sf) {
    let changed = false;
    if (dev && dev.length > 20 && dev !== lastDevToken) {
      lastDevToken = dev;
      changed = true;
    }
    if (user && user.length > 20 && user !== lastUserToken) {
      lastUserToken = user;
      changed = true;
    }
    if (sf && sf.length >= 2 && sf !== lastStorefront) {
      lastStorefront = sf.toLowerCase();
      changed = true;
    }
    if (changed) {
      emit({
        type: "tokens_captured",
        developer_token: lastDevToken,
        media_user_token: lastUserToken,
        storefront: lastStorefront,
      });
    }
  }

  function scanCookiesAndMusicKit() {
    try {
      const m = document.cookie.match(/(?:^|;\s*)media-user-token=([^;]+)/);
      if (m && m[1]) {
        reportTokens(null, decodeURIComponent(m[1]), null);
      }
    } catch (_) {}

    try {
      if (window.MusicKit && typeof window.MusicKit.getInstance === "function") {
        const mk = window.MusicKit.getInstance();
        if (mk) {
          const dev = mk.developerToken || null;
          const user = mk.musicUserToken || null;
          const sf = mk.storefrontId || mk.storefrontCountryCode || null;
          reportTokens(dev, user, sf);
          attachMusicKitEvents(mk);
        }
      }
    } catch (_) {}

    try {
      const meta = document.querySelector('meta[name="desktop-music-app/config/environment"]');
      if (meta && meta.content) {
        const cfg = JSON.parse(decodeURIComponent(meta.content));
        const dev = cfg?.MEDIA_API?.token;
        if (dev) reportTokens(dev, null, null);
      }
    } catch (_) {}
  }

  // Intercept fetch headers to capture Apple Music's web bearer & user tokens seamlessly.
  const origFetch = window.fetch;
  if (typeof origFetch === "function") {
    window.fetch = function (input, init) {
      try {
        const headers = (init && init.headers) || (input && input.headers);
        if (headers) {
          let auth = null;
          let mut = null;
          if (typeof headers.get === "function") {
            auth = headers.get("Authorization") || headers.get("authorization");
            mut = headers.get("Music-User-Token") || headers.get("music-user-token") || headers.get("Media-User-Token");
          } else if (typeof headers === "object") {
            auth = headers.Authorization || headers.authorization;
            mut = headers["Music-User-Token"] || headers["music-user-token"] || headers["Media-User-Token"];
          }
          const dev = auth && auth.startsWith("Bearer ") ? auth.slice(7).trim() : null;
          reportTokens(dev, mut, null);
        }
      } catch (_) {}
      return origFetch.apply(this, arguments);
    };
  }

  let stationMode = false;
  // A finished song reports both "ended" and "completed"; only the first counts.
  let endedSent = false;
  // `setQueue` is slow: plays run one at a time and only the newest one starts.
  let playSeq = 0;
  let playChain = Promise.resolve();

  function getMusicKit() {
    if (!window.MusicKit) return null;
    try {
      return window.MusicKit.getInstance();
    } catch (_) {
      if (pendingConfig && typeof window.MusicKit.configure === "function") {
        try {
          window.MusicKit.configure({
            developerToken: pendingConfig.developer_token,
            app: { name: "Apple Music Re-Maked", build: "0.1.2" },
          });
          return window.MusicKit.getInstance();
        } catch (e) {
          emit({ type: "error", message: "MusicKit configure failed: " + String(e) });
        }
      }
      return null;
    }
  }

  function pushState(mk) {
    if (!mk) return;
    try {
      const state = mk.playbackState;
      // MusicKit v3 PlaybackStates: 1=loading, 2=playing, 3=paused, 4=stopped, 5=ended, 8=waiting, 9=stalled
      const playing = state === 2 || mk.isPlaying === true;
      const buffering = state === 1 || state === 8 || state === 9;
      const posMs = Math.max(0, Math.round((mk.currentPlaybackTime || 0) * 1000));
      const durMs = Math.max(0, Math.round((mk.currentPlaybackDuration || 0) * 1000));
      const vol = typeof mk.volume === "number" ? mk.volume : 1.0;
      const currentId = mk.nowPlayingItem ? String(mk.nowPlayingItem.id || "") : null;
      emit({
        type: "state",
        playing,
        buffering,
        position_ms: posMs,
        duration_ms: durMs,
        volume: vol,
        current_id: currentId || null,
      });
    } catch (_) {}
  }

  function attachMusicKitEvents(mk) {
    if (attachedListeners || !mk) return;
    attachedListeners = true;
    try {
      mk.addEventListener("playbackStateDidChange", function (ev) {
        pushState(mk);
        if (ev && ev.state === 2) {
          endedSent = false;
        } else if (ev && (ev.state === 5 || ev.state === 10) && !endedSent) {
          endedSent = true;
          emit({ type: "ended" });
        }
      });
      mk.addEventListener("mediaItemDidChange", function () {
        pushState(mk);
        if (stationMode) {
          try {
            const it = mk.nowPlayingItem;
            if (it) {
              const a = it.attributes || {};
              emit({
                type: "now_playing",
                id: String(it.id || ""),
                title: String(a.name || it.title || ""),
                artist: String(a.artistName || it.artistName || ""),
                album: String(a.albumName || it.albumName || ""),
                artwork_url: a.artwork && a.artwork.url ? String(a.artwork.url) : null,
                duration_ms: Number(a.durationInMillis || it.playbackDuration || 0),
              });
            }
          } catch (_) {}
        }
      });
      mk.addEventListener("playbackTimeDidChange", function () {
        pushState(mk);
      });
    } catch (_) {}
    if (!stateTimer) {
      stateTimer = setInterval(function () {
        const inst = getMusicKit();
        if (inst && inst.isPlaying) {
          pushState(inst);
        }
      }, 450);
    }
  }

  window.__appleMusicHandleCommand = async function (cmd) {
    try {
      scanCookiesAndMusicKit();
      const mk = getMusicKit();
      switch (cmd.type) {
        case "configure": {
          pendingConfig = cmd;
          if (cmd.developer_token || cmd.media_user_token) {
            reportTokens(cmd.developer_token, cmd.media_user_token, cmd.storefront);
          }
          if (mk) {
            attachMusicKitEvents(mk);
            if (cmd.bitrate && window.MusicKit && window.MusicKit.PlaybackBitrate) {
              mk.bitrate =
                cmd.bitrate === "STANDARD"
                  ? window.MusicKit.PlaybackBitrate.STANDARD
                  : window.MusicKit.PlaybackBitrate.HIGH;
            }
          }
          emit({ type: "ready" });
          break;
        }
        case "play": {
          if (!mk) {
            emit({
              type: "error",
              message: "MusicKit instance not ready yet. Please sign in to Apple Music first.",
            });
            return;
          }
          attachMusicKitEvents(mk);
          stationMode = false;
          const opts = cmd.is_library
            ? { librarySong: cmd.song_id, startPlaying: true }
            : { song: cmd.song_id, startPlaying: true };
          const seq = ++playSeq;
          playChain = playChain
            .catch(function () {})
            .then(async function () {
              if (seq !== playSeq) return;
              await mk.setQueue(opts);
              if (seq !== playSeq) return;
              if (!mk.isPlaying) {
                await mk.play();
              }
              if (cmd.start_ms && cmd.start_ms > 0) {
                await mk.seekToTime(cmd.start_ms / 1000.0);
              }
            });
          await playChain;
          pushState(mk);
          break;
        }
        case "play_station": {
          if (!mk) return;
          attachMusicKitEvents(mk);
          stationMode = true;
          playSeq++;
          await mk.setQueue({ station: cmd.station_id, startPlaying: true });
          if (!mk.isPlaying) {
            await mk.play();
          }
          pushState(mk);
          break;
        }
        case "skip_next": {
          if (mk) {
            await mk.skipToNextItem();
            pushState(mk);
          }
          break;
        }
        case "pause": {
          if (mk) {
            await mk.pause();
            pushState(mk);
          }
          break;
        }
        case "resume": {
          if (mk) {
            await mk.play();
            pushState(mk);
          }
          break;
        }
        case "stop": {
          if (mk) {
            await mk.stop();
            pushState(mk);
          }
          break;
        }
        case "seek": {
          if (mk) {
            await mk.seekToTime((cmd.position_ms || 0) / 1000.0);
            pushState(mk);
          }
          break;
        }
        case "set_volume": {
          if (mk) {
            mk.volume = Math.max(0, Math.min(1, Number(cmd.volume) || 0));
            pushState(mk);
          }
          break;
        }
      }
    } catch (err) {
      emit({ type: "error", message: String(err && err.message ? err.message : err) });
    }
  };

  setInterval(scanCookiesAndMusicKit, 1500);
  window.addEventListener("load", function () {
    scanCookiesAndMusicKit();
    emit({ type: "ready" });
  });
  scanCookiesAndMusicKit();
  emit({ type: "ready" });
})();
