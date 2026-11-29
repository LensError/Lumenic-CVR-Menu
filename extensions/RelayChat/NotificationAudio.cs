using System;
using System.Collections.Concurrent;
using UnityEngine;

namespace RelayChat
{
    internal enum NotificationSoundKind
    {
        PrivateMessage,
        GlobalMessage,
        Invite
    }

    /// <summary>
    /// Procedural VR-friendly notification chimes synthesized once into AudioClips in RAM.
    /// Thread-safe: Request() may be called from WebSocket threads; Tick() plays on Unity main thread.
    /// </summary>
    internal sealed class NotificationAudio : IDisposable
    {
        private const int SampleRate = 44100;
        private const float GlobalCooldownSecs = 3.0f;

        private readonly ConcurrentQueue<(NotificationSoundKind Kind, float Volume, bool BypassCooldown)> _queue =
            new ConcurrentQueue<(NotificationSoundKind, float, bool)>();

        private GameObject _host;
        private AudioSource _source;
        private AudioClip _privateClip;
        private AudioClip _globalClip;
        private AudioClip _inviteClip;
        private float _lastGlobalPlayTime = -10f;
        private bool _disposed;

        public void Request(NotificationSoundKind kind, float volume, bool bypassCooldown = false)
        {
            if (_disposed)
                return;
            _queue.Enqueue((kind, Mathf.Clamp01(volume), bypassCooldown));
        }

        public void Tick()
        {
            if (_disposed || _queue.IsEmpty)
                return;

            EnsureInitialized();
            if (_source == null)
                return;

            while (_queue.TryDequeue(out var req))
            {
                if (req.Kind == NotificationSoundKind.GlobalMessage && !req.BypassCooldown)
                {
                    float now = Time.unscaledTime;
                    if (now - _lastGlobalPlayTime < GlobalCooldownSecs)
                        continue;
                    _lastGlobalPlayTime = now;
                }

                AudioClip clip = req.Kind switch
                {
                    NotificationSoundKind.PrivateMessage => _privateClip,
                    NotificationSoundKind.GlobalMessage => _globalClip,
                    NotificationSoundKind.Invite => _inviteClip,
                    _ => null
                };

                if (clip != null && req.Volume > 0.005f)
                {
                    _source.PlayOneShot(clip, req.Volume);
                }
            }
        }

        private void EnsureInitialized()
        {
            if (_source != null)
                return;

            try
            {
                _host = new GameObject("RelayChat_NotificationAudio");
                UnityEngine.Object.DontDestroyOnLoad(_host);
                _source = _host.AddComponent<AudioSource>();
                _source.playOnAwake = false;
                _source.loop = false;
                _source.spatialBlend = 0f;
                _source.ignoreListenerPause = true;

                _privateClip = BuildPrivateClip();
                _globalClip = BuildGlobalClip();
                _inviteClip = BuildInviteClip();
            }
            catch
            {
                // Audio device may not be ready yet
            }
        }

        private static AudioClip BuildPrivateClip()
        {
            // Soft two-tone ascending chime: C6 (1046.5 Hz) -> G6 (1568 Hz)
            float totalSecs = 0.34f;
            float[] buf = new float[(int)(SampleRate * totalSecs)];
            MixTone(buf, 1046.5f, 0.0f, 0.16f, 0.28f, 0.12f);
            MixTone(buf, 1568.0f, 0.085f, 0.22f, 0.24f, 0.10f);
            return CreateClip("RelayChat_Private", buf);
        }

        private static AudioClip BuildGlobalClip()
        {
            // Subtle soft droplet: 587.33 Hz -> 783.99 Hz pitch glide
            float totalSecs = 0.14f;
            int len = (int)(SampleRate * totalSecs);
            float[] buf = new float[len];
            double phase = 0.0;
            for (int i = 0; i < len; i++)
            {
                float t = (float)i / SampleRate;
                if (t > 0.11f)
                    break;

                float glide = Mathf.Clamp01(t / 0.06f);
                float freq = 587.33f * Mathf.Pow(783.99f / 587.33f, glide);
                phase += 2.0 * Math.PI * freq / SampleRate;

                float env = t < 0.006f
                    ? (t / 0.006f)
                    : Mathf.Exp(-6.5f * ((t - 0.006f) / 0.104f));
                buf[i] = (float)Math.Sin(phase) * env * 0.22f;
            }
            return CreateClip("RelayChat_Global", buf);
        }

        private static AudioClip BuildInviteClip()
        {
            // Crisp 3-note arpeggio: A5 -> C#6 -> E6
            float totalSecs = 0.46f;
            float[] buf = new float[(int)(SampleRate * totalSecs)];
            MixTone(buf, 880.0f, 0.0f, 0.14f, 0.25f, 0.14f);
            MixTone(buf, 1108.73f, 0.075f, 0.16f, 0.24f, 0.14f);
            MixTone(buf, 1318.51f, 0.15f, 0.28f, 0.26f, 0.12f);
            return CreateClip("RelayChat_Invite", buf);
        }

        private static void MixTone(float[] buf, float freq, float startSec, float durSec, float amp, float harmonic2)
        {
            int start = (int)(startSec * SampleRate);
            int count = (int)(durSec * SampleRate);
            int end = Math.Min(buf.Length, start + count);
            float attack = 0.008f;

            for (int i = start; i < end; i++)
            {
                float t = (float)(i - start) / SampleRate;
                float env = t < attack
                    ? (t / attack)
                    : Mathf.Exp(-6.2f * ((t - attack) / Math.Max(0.01f, durSec - attack)));

                double p1 = 2.0 * Math.PI * freq * t;
                double p2 = 2.0 * Math.PI * (freq * 2.0) * t;
                // Soft triangle approximation for 2nd harmonic
                float tri2 = (float)(2.0 / Math.PI * Math.Asin(Math.Sin(p2)));
                float sample = ((float)Math.Sin(p1) + tri2 * harmonic2) * env * amp;
                buf[i] = Mathf.Clamp(buf[i] + sample, -0.95f, 0.95f);
            }
        }

        private static AudioClip CreateClip(string name, float[] samples)
        {
            AudioClip clip = AudioClip.Create(name, samples.Length, 1, SampleRate, false);
            clip.SetData(samples, 0);
            return clip;
        }

        public void Dispose()
        {
            if (_disposed)
                return;
            _disposed = true;

            if (_privateClip != null) UnityEngine.Object.Destroy(_privateClip);
            if (_globalClip != null) UnityEngine.Object.Destroy(_globalClip);
            if (_inviteClip != null) UnityEngine.Object.Destroy(_inviteClip);
            if (_host != null) UnityEngine.Object.Destroy(_host);

            _privateClip = null;
            _globalClip = null;
            _inviteClip = null;
            _source = null;
            _host = null;
        }
    }
}
