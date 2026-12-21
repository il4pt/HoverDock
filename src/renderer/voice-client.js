(function () {
  const RATE = 16000;
  function wav(chunks, length) {
    const pcm = new Int16Array(length);
    let o = 0;
    for (const c of chunks) for (let i = 0; i < c.length; i++) pcm[o++] = Math.max(-1, Math.min(1, c[i])) * 0x7fff;
    const buf = new ArrayBuffer(44 + pcm.length * 2), v = new DataView(buf);
    const str = (off, s) => { for (let i = 0; i < s.length; i++) v.setUint8(off + i, s.charCodeAt(i)); };
    str(0, 'RIFF'); v.setUint32(4, 36 + pcm.length * 2, true); str(8, 'WAVE'); str(12, 'fmt ');
    v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, RATE, true);
    v.setUint32(28, RATE * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true); str(36, 'data'); v.setUint32(40, pcm.length * 2, true);
    new Int16Array(buf, 44).set(pcm);
    return new Uint8Array(buf);
  }

  window.VoiceClient = function (view) {
    let rec = null, thinking = false, starting = false, startedAt = 0;
    let convo = null;
    let speaking = null;

    function say(text) {
      return new Promise(async (resolve) => {
        if (!text) return resolve();
        const s = (view.settings && view.settings()) || {};
        const v = s.voice || {};
        let bytes = null;
        if (v.catVoice !== 'windows') { try { bytes = await hd.voiceSpeak(text); } catch {} }
        let raf = 0, done = false;
        const finish = () => {
          if (done) return;
          done = true;
          cancelAnimationFrame(raf);
          speaking = null;
          view.level && view.level(0);
          view.talking && view.talking(false);
          resolve();
        };
        view.talking && view.talking(true);
        if (bytes && bytes.byteLength > 100) {
          const url = URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }));
          const audio = new Audio(url);
          let ac = null;
          try {
            ac = new AudioContext();
            const src = ac.createMediaElementSource(audio), an = ac.createAnalyser();
            an.fftSize = 512;
            src.connect(an); an.connect(ac.destination);
            const data = new Float32Array(an.fftSize);
            const tick = () => {
              an.getFloatTimeDomainData(data);
              let sum = 0;
              for (const x of data) sum += x * x;
              view.level && view.level(Math.min(1, Math.sqrt(sum / data.length) * 6));
              raf = requestAnimationFrame(tick);
            };
            tick();
          } catch {}
          const end = () => { URL.revokeObjectURL(url); try { ac && ac.close(); } catch {} finish(); };
          audio.onended = end;
          audio.onerror = end;
          speaking = { stop() { audio.pause(); end(); } };
          audio.play().catch(end);
          return;
        }
        try {
          const u = new SpeechSynthesisUtterance(text);
          const page = document.documentElement.lang;
          u.lang = /[а-я]/i.test(text) ? 'ru-RU' : /[ğışĞİŞ]/.test(text) ? 'tr-TR' : page && page !== 'en' && page !== 'ru' ? page : 'en-US';
          const all = speechSynthesis.getVoices();
          const chosen = (v.voiceName && all.find((x) => x.name === v.voiceName)) || all.find((x) => x.lang.toLowerCase().startsWith(u.lang.slice(0, 2)));
          if (chosen) { u.voice = chosen; u.lang = chosen.lang; }
          u.rate = 1.05;
          u.pitch = 1.45;
          const t0 = performance.now();
          const tick = () => { view.level && view.level(0.25 + 0.2 * Math.abs(Math.sin((performance.now() - t0) / 90))); raf = requestAnimationFrame(tick); };
          tick();
          u.onend = finish;
          u.onerror = finish;
          speaking = { stop() { speechSynthesis.cancel(); finish(); } };
          speechSynthesis.cancel();
          speechSynthesis.speak(u);
          setTimeout(finish, 20000 + text.length * 120);
        } catch { finish(); }
      });
    }

    function endConvo(title, sub) {
      convo = null;
      if (title) { view.show('reply', title, sub || ''); view.hide(3500); }
    }

    async function listen(mode = 'command') {
      if (speaking) { speaking.stop(); return endConvo('Talk later', ''); }
      if (starting) return;
      if (rec) {
        if (performance.now() - startedAt > 600) {
          if (convo && !rec.heard()) { rec.cancel(); return endConvo('Talk later', ''); }
          rec.stop();
        }
        return;
      }
      if (thinking) return;
      if (mode === 'chat' && !convo) convo = { history: [] };
      if (mode !== 'chat') convo = null;
      starting = true;
      startedAt = performance.now();
      let stream;
      try {
        stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true, autoGainControl: true } });
      } catch {
        starting = false;
        convo = null;
        view.show('error', 'No microphone', 'HoverDock was not allowed to use the microphone. Allow it in your system privacy settings.');
        return view.hide(6000);
      }
      starting = false;
      view.sound && view.sound(true);
      const ac = new AudioContext({ sampleRate: RATE });
      if (ac.state === 'suspended') ac.resume().catch(() => {});
      const src = ac.createMediaStreamSource(stream);
      const proc = ac.createScriptProcessor(2048, 1, 1);
      const an = ac.createAnalyser();
      an.fftSize = 512;
      src.connect(an);
      src.connect(proc);
      proc.connect(ac.destination);
      const chunks = [];
      let length = 0, heard = false, quietFor = 0, loudRun = 0, floor = -1, smooth = 0;
      const started = performance.now();
      const level = new Float32Array(an.fftSize);
      let raf = 0;
      const tick = () => {
        an.getFloatTimeDomainData(level);
        let sum = 0;
        for (const x of level) sum += x * x;
        view.level && view.level(Math.min(1, Math.sqrt(sum / level.length) * 9));
        raf = requestAnimationFrame(tick);
      };
      tick();
      const patience = mode === 'chat' ? 8 : 6;
      const longest = mode === 'dictate' ? 45 : 15;
      proc.onaudioprocess = (e) => {
        const d = e.inputBuffer.getChannelData(0);
        chunks.push(new Float32Array(d));
        length += d.length;
        let sum = 0;
        for (const x of d) sum += x * x;
        const rms = Math.sqrt(sum / d.length);
        const age = (performance.now() - started) / 1000;
        smooth = smooth ? smooth * 0.6 + rms * 0.4 : rms;
        if (floor < 0) floor = rms;
        else if (smooth < floor) floor = smooth;
        else if (!heard || smooth < floor * 2) floor = floor * 0.97 + smooth * 0.03;
        const talk = Math.max(0.02, floor * 2.2);
        const quiet = Math.max(0.012, floor * 1.5);
        if (smooth > talk) { loudRun++; if (loudRun >= 2) heard = true; } else loudRun = 0;
        if (smooth > quiet) quietFor = 0;
        else quietFor += d.length / RATE;
        if ((heard && quietFor > 1.1) || (!heard && age > patience) || age > longest) session.stop();
      };
      const titles = { chat: 'Listening…', dictate: 'Dictating… speak freely', command: 'Listening…' };
      const subs = { chat: 'Talk to me. Press the shortcut again to stop.', dictate: 'Stops when you pause. The clean text is typed where your cursor is.', command: 'Ask anything, or tell me what to do.' };
      view.show('listening', titles[mode], convo && convo.history.length ? '' : subs[mode]);
      const release = () => {
        cancelAnimationFrame(raf);
        proc.onaudioprocess = null;
        try { src.disconnect(); proc.disconnect(); } catch {}
        stream.getTracks().forEach((t) => t.stop());
        ac.close();
        view.level && view.level(0);
        view.sound && view.sound(false);
      };
      const session = {
        stopped: false,
        heard: () => heard,
        cancel() { if (session.stopped) return; session.stopped = true; if (rec === session) rec = null; release(); },
        async stop() {
          if (session.stopped) return;
          session.stopped = true;
          if (rec === session) rec = null;
          release();
          if (!heard) {
            if (convo && convo.history.length) return endConvo('Talk later', 'Press the shortcut whenever you want to chat again.');
            convo = null;
            view.show('error', "I didn't hear anything", 'Try again a little closer to the microphone.');
            return view.hide(3500);
          }
          thinking = true;
          view.show('thinking', mode === 'dictate' ? 'Cleaning it up…' : 'Thinking…');
          let res;
          try { res = await hd.voiceProcess(wav(chunks, length), mode, convo ? convo.history : undefined); } catch (e) { res = { error: 'HoverDock could not reach the AI. Try again.' }; } finally { thinking = false; }
          if (!res) res = { error: 'No answer came back. Try again.' };
          if (res.error === 'needs-key') {
            convo = null;
            view.show('error', 'Connect an AI to talk to me', 'Free with a Google Gemini key. It takes a minute.', [{ label: 'Set up voice', run: () => hd.openMenu('voice') }]);
            return view.hide(12000);
          }
          if (res.error) { convo = null; view.show('error', 'Something went wrong', res.error); return view.hide(7000); }
          res.done = res.done || [];
          const title = res.reply || res.done[0] || (mode === 'dictate' ? 'Typed' : 'Done');
          view.show('reply', title, res.transcript ? `“${res.transcript}”` : '');
          view.done && view.done(res);

          if (mode === 'command' && res.startChat) convo = { history: [] };
          const chatting = !!convo;
          if (chatting) {
            convo.history.push({ role: 'user', text: res.transcript || '' }, { role: 'model', text: res.reply || '' });
            convo.history = convo.history.slice(-12);
          }
          const s = (view.settings && view.settings()) || {};
          if (chatting || (s.voice && s.voice.speak)) {
            const mine = convo;
            await say(res.reply);
            if (chatting && convo === mine && !res.end) return listen('chat');
            if (chatting && res.end) convo = null;
            return view.hide(1800);
          }
          view.hide(Math.min(12000, 4500 + title.length * 60));
        }
      };
      rec = session;
    }
    return {
      listen,
      say,
      busy: () => !!rec || thinking || !!speaking || starting,
      stop() { if (speaking) speaking.stop(); if (rec) rec.cancel(); convo = null; }
    };
  };
})();
