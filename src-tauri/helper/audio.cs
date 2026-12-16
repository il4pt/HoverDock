using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

namespace HoverDockAudio
{
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator
    {
        int EnumAudioEndpoints(int dataFlow, int stateMask, out IntPtr devices);
        int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice endpoint);
    }

    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice
    {
        int Activate(ref Guid iid, int clsCtx, IntPtr activationParams, [MarshalAs(UnmanagedType.IUnknown)] out object iface);
    }

    [ComImport, Guid("1CB9AD4C-DBFA-4C32-B178-C2F568A703B2"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioClient
    {
        int Initialize(int shareMode, uint streamFlags, long bufferDuration, long periodicity, IntPtr format, IntPtr sessionGuid);
        int GetBufferSize(out uint frames);
        int GetStreamLatency(out long latency);
        int GetCurrentPadding(out uint padding);
        int IsFormatSupported(int shareMode, IntPtr format, out IntPtr closest);
        int GetMixFormat(out IntPtr format);
        int GetDevicePeriod(out long defaultPeriod, out long minimumPeriod);
        int Start();
        int Stop();
        int Reset();
        int SetEventHandle(IntPtr handle);
        int GetService(ref Guid iid, [MarshalAs(UnmanagedType.IUnknown)] out object service);
    }

    [ComImport, Guid("C8ADBD64-E71E-48A0-A4DE-185C395CD317"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioCaptureClient
    {
        int GetBuffer(out IntPtr data, out uint frames, out uint flags, out ulong devicePosition, out ulong qpcPosition);
        int ReleaseBuffer(uint frames);
        int GetNextPacketSize(out uint frames);
    }

    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")]
    class MMDeviceEnumerator { }

    public static class Loopback
    {
        const uint LOOPBACK = 0x00020000;
        const uint SILENT = 0x2;

        public static int Run(int parentPid)
        {
            if (parentPid > 0)
            {
                var watch = new Thread(() =>
                {
                    while (true)
                    {
                        Thread.Sleep(1000);
                        try { if (Process.GetProcessById(parentPid).HasExited) Environment.Exit(0); }
                        catch { Environment.Exit(0); }
                    }
                });
                watch.IsBackground = true;
                watch.Start();
            }
            var err = Console.Error;
            var output = Console.OpenStandardOutput();
            IAudioClient client;
            IAudioCaptureClient capture;
            int rate, channels, bits, block;
            bool isFloat;
            try
            {
                var en = (IMMDeviceEnumerator)new MMDeviceEnumerator();
                IMMDevice dev;
                Marshal.ThrowExceptionForHR(en.GetDefaultAudioEndpoint(0, 0, out dev));
                var iid = typeof(IAudioClient).GUID;
                object o;
                Marshal.ThrowExceptionForHR(dev.Activate(ref iid, 23, IntPtr.Zero, out o));
                client = (IAudioClient)o;
                IntPtr fmt;
                Marshal.ThrowExceptionForHR(client.GetMixFormat(out fmt));
                int tag = Marshal.ReadInt16(fmt, 0);
                channels = Marshal.ReadInt16(fmt, 2);
                rate = Marshal.ReadInt32(fmt, 4);
                block = Marshal.ReadInt16(fmt, 12);
                bits = Marshal.ReadInt16(fmt, 14);
                isFloat = tag == 3;
                if (tag == unchecked((short)0xFFFE))
                {
                    var sub = new byte[16];
                    Marshal.Copy(fmt + 24, sub, 0, 16);
                    isFloat = new Guid(sub) == new Guid("00000003-0000-0010-8000-00aa00389b71");
                }
                Marshal.ThrowExceptionForHR(client.Initialize(0, LOOPBACK, 10000000, 0, fmt, IntPtr.Zero));
                var cid = typeof(IAudioCaptureClient).GUID;
                object c;
                Marshal.ThrowExceptionForHR(client.GetService(ref cid, out c));
                capture = (IAudioCaptureClient)c;
                Marshal.ThrowExceptionForHR(client.Start());
            }
            catch (Exception e)
            {
                err.WriteLine("ERROR " + e.Message);
                err.Flush();
                return 1;
            }

            err.WriteLine("FORMAT " + rate + " " + channels + " " + bits + " " + (isFloat ? "float" : "int"));
            err.Flush();

            var clock = Stopwatch.StartNew();
            long written = 0;
            var buf = new byte[block * rate];
            try
            {
                while (true)
                {
                    Thread.Sleep(10);
                    uint next;
                    capture.GetNextPacketSize(out next);
                    while (next > 0)
                    {
                        IntPtr data; uint frames, flags; ulong p1, p2;
                        Marshal.ThrowExceptionForHR(capture.GetBuffer(out data, out frames, out flags, out p1, out p2));
                        int bytes = (int)frames * block;
                        if (bytes > buf.Length) buf = new byte[bytes];
                        if ((flags & SILENT) != 0) Array.Clear(buf, 0, bytes);
                        else Marshal.Copy(data, buf, 0, bytes);
                        output.Write(buf, 0, bytes);
                        written += frames;
                        capture.ReleaseBuffer(frames);
                        capture.GetNextPacketSize(out next);
                    }
                    long expected = clock.ElapsedTicks * rate / Stopwatch.Frequency;
                    long missing = expected - written - rate / 50;
                    if (missing > rate / 10)
                    {
                        while (missing > 0)
                        {
                            int f = (int)Math.Min(missing, rate);
                            Array.Clear(buf, 0, f * block);
                            output.Write(buf, 0, f * block);
                            written += f;
                            missing -= f;
                        }
                    }
                    output.Flush();
                }
            }
            catch (IOException) { return 0; }
            catch (Exception e) { err.WriteLine("ERROR " + e.Message); return 1; }
            finally { try { client.Stop(); } catch { } }
        }
    }
}
