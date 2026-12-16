using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Automation;

namespace HoverDockShell
{
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }

    [ComImport, Guid("6D5140C1-7436-11CE-8034-00AA006009FA"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IServiceProvider { [PreserveSig] int QueryService(ref Guid sid, ref Guid iid, out IntPtr ppv); }

    [ComImport, Guid("000214E2-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellBrowser
    {
        void GetWindow(); void ContextSensitiveHelp(); void InsertMenusSB(); void SetMenuSB(); void RemoveMenusSB();
        void SetStatusTextSB(); void EnableModelessSB(); void TranslateAcceleratorSB(); void BrowseObject();
        void GetViewStateStream(); void GetControlWindow(); void SendControlMsg();
        [PreserveSig] int QueryActiveShellView(out IntPtr ppshv);
    }

    [ComImport, Guid("000214E3-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellView { [PreserveSig] int GetWindow(out IntPtr hwnd); }

    [ComImport, Guid("CDE725B0-CCC9-4519-917E-325D72FAB4CE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IFolderView
    {
        void GetCurrentViewMode(); void SetCurrentViewMode();
        [PreserveSig] int GetFolder(ref Guid riid, out IntPtr ppv);
        [PreserveSig] int Item(int index, out IntPtr pidl);
        [PreserveSig] int ItemCount(uint flags, out int count);
        void Items(); void GetSelectionMarkedItem(); void GetFocusedItem();
        [PreserveSig] int GetItemPosition(IntPtr pidl, out POINT pt);
        [PreserveSig] int GetSpacing(ref POINT pt);
    }

    [ComImport, Guid("000214E6-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellFolder
    {
        void ParseDisplayName(); void EnumObjects(); void BindToObject(); void BindToStorage(); void CompareIDs();
        void CreateViewObject(); void GetAttributesOf(); void GetUIObjectOf();
        [PreserveSig] int GetDisplayNameOf(IntPtr pidl, uint flags, IntPtr strret);
    }

    static class Native
    {
        [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr ctx);
        [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
        [DllImport("user32.dll")] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, string title);
        [DllImport("user32.dll")] public static extern IntPtr FindWindow(string cls, string title);
        [DllImport("user32.dll")] public static extern int SetWindowRgn(IntPtr h, IntPtr rgn, bool redraw);
        [DllImport("user32.dll")] public static extern int GetWindowRgn(IntPtr h, IntPtr rgn);
        [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr h);
        [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
        public delegate bool EnumProc(IntPtr h, IntPtr l);
        [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
        [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
        [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
        [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint cmd);
        [DllImport("gdi32.dll")] public static extern IntPtr CreateRoundRectRgn(int l, int t, int r, int b, int w, int h);
        [DllImport("gdi32.dll")] public static extern IntPtr CreateRectRgn(int l, int t, int r, int b);
        [DllImport("gdi32.dll")] public static extern int CombineRgn(IntPtr dst, IntPtr a, IntPtr b, int mode);
        [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr o);
        [DllImport("shlwapi.dll", CharSet = CharSet.Unicode)] public static extern int StrRetToBuf(IntPtr strret, IntPtr pidl, StringBuilder buf, int len);
        public static void PerMonitor() { try { SetThreadDpiAwarenessContext(new IntPtr(-4)); } catch { } }
    }

    public static class Desktop
    {
        static string Esc(string s) { return s.Replace("\\", "\\\\").Replace("\"", "\\\""); }

        public static string Icons()
        {
            Native.PerMonitor();
            Type t = Type.GetTypeFromCLSID(new Guid("9BA05972-F6A8-11CF-A442-00A0C90A8F39"));
            object windows = Activator.CreateInstance(t);
            object loc = 0, root = null;
            object[] args = new object[] { loc, root, 8 , 0, 1  };
            var mods = new System.Reflection.ParameterModifier(5); mods[3] = true;
            object disp = t.InvokeMember("FindWindowSW", System.Reflection.BindingFlags.InvokeMethod, null, windows, args,
                new System.Reflection.ParameterModifier[] { mods }, null, null);
            var sp = (IServiceProvider)disp;
            Guid sidTop = new Guid("4C96BE40-915C-11CF-99D3-00AA004AE837"), iidBrowser = typeof(IShellBrowser).GUID;
            IntPtr pb;
            Marshal.ThrowExceptionForHR(sp.QueryService(ref sidTop, ref iidBrowser, out pb));
            var browser = (IShellBrowser)Marshal.GetObjectForIUnknown(pb); Marshal.Release(pb);
            IntPtr pv;
            Marshal.ThrowExceptionForHR(browser.QueryActiveShellView(out pv));
            var view = (IShellView)Marshal.GetObjectForIUnknown(pv); Marshal.Release(pv);
            var fv = (IFolderView)view;
            Guid iidFolder = typeof(IShellFolder).GUID;
            IntPtr pf;
            Marshal.ThrowExceptionForHR(fv.GetFolder(ref iidFolder, out pf));
            var folder = (IShellFolder)Marshal.GetObjectForIUnknown(pf); Marshal.Release(pf);

            IntPtr defView; view.GetWindow(out defView);
            IntPtr list = Native.FindWindowEx(defView, IntPtr.Zero, "SysListView32", null);
            RECT r; Native.GetWindowRect(list != IntPtr.Zero ? list : defView, out r);
            POINT spacing = new POINT(); fv.GetSpacing(ref spacing);
            uint dpi = 96; try { dpi = Native.GetDpiForWindow(list != IntPtr.Zero ? list : defView); } catch { }

            var sb = new StringBuilder();
            sb.Append("{\"origin\":[" + r.Left + "," + r.Top + "],\"spacing\":[" + spacing.X + "," + spacing.Y + "],\"dpi\":" + dpi + ",\"items\":[");
            int count; fv.ItemCount(2 , out count);
            IntPtr strret = Marshal.AllocCoTaskMem(1024);
            bool first = true;
            for (int i = 0; i < count; i++)
            {
                IntPtr pidl;
                if (fv.Item(i, out pidl) != 0) continue;
                try
                {
                    POINT pt;
                    if (fv.GetItemPosition(pidl, out pt) != 0) continue;
                    if (folder.GetDisplayNameOf(pidl, 0x8000 , strret) != 0) continue;
                    var name = new StringBuilder(1024);
                    Native.StrRetToBuf(strret, pidl, name, name.Capacity);
                    if (!first) sb.Append(',');
                    first = false;
                    sb.Append("{\"p\":\"" + Esc(name.ToString()) + "\",\"x\":" + pt.X + ",\"y\":" + pt.Y + "}");
                }
                finally { Marshal.FreeCoTaskMem(pidl); }
            }
            Marshal.FreeCoTaskMem(strret);
            sb.Append("]}");
            return sb.ToString();
        }
    }

    public static class Taskbar
    {
        public static bool On = false;
        public static string Style = "island";
        public static int Margin = 5;
        public static int Radius = 0;
        static readonly Dictionary<IntPtr, List<RECT>> shown = new Dictionary<IntPtr, List<RECT>>();

        static List<IntPtr> Bars()
        {
            var bars = new List<IntPtr>();
            IntPtr main = Native.FindWindow("Shell_TrayWnd", null);
            if (main != IntPtr.Zero) bars.Add(main);
            IntPtr h = IntPtr.Zero;
            while ((h = Native.FindWindowEx(IntPtr.Zero, h, "Shell_SecondaryTrayWnd", null)) != IntPtr.Zero) bars.Add(h);
            return bars;
        }

        static readonly Condition Buttons = new OrCondition(
            new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.Button),
            new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.MenuItem),
            new PropertyCondition(AutomationElement.ControlTypeProperty, ControlType.ToolBar));

        static List<RECT> Target(IntPtr bar, RECT wr)
        {
            var spans = new List<int[]>();
            AutomationElementCollection found = AutomationElement.FromHandle(bar).FindAll(TreeScope.Descendants, Buttons);
            int H = wr.Bottom - wr.Top, W = wr.Right - wr.Left;
            foreach (AutomationElement e in found)
            {
                System.Windows.Rect b;
                try { b = e.Current.BoundingRectangle; } catch { continue; }
                if (b.IsEmpty || b.Width < 4 || b.Width > W * 0.6 || b.Height > H + 4) continue;
                int l = (int)b.Left - wr.Left, r = (int)b.Right - wr.Left;
                if (r <= 0 || l >= W) continue;
                spans.Add(new int[] { Math.Max(0, l), Math.Min(W, r) });
            }
            var pills = new List<RECT>();
            if (spans.Count == 0) return pills;
            spans.Sort((a, b) => a[0].CompareTo(b[0]));
            uint dpi = 96; try { dpi = Native.GetDpiForWindow(bar); } catch { }
            double k = dpi / 96.0;
            int gap = (int)(56 * k), pad = (int)(6 * k), m = (int)(Margin * k);
            int s = spans[0][0], e2 = spans[0][1];
            for (int i = 1; i <= spans.Count; i++)
            {
                if (i < spans.Count && (Style == "floating" || spans[i][0] - e2 < gap)) { e2 = Math.Max(e2, spans[i][1]); continue; }
                var p = new RECT { Left = Math.Max(0, s - pad), Right = Math.Min(W, e2 + pad), Top = m, Bottom = H - m };
                pills.Add(p);
                if (i < spans.Count) { s = spans[i][0]; e2 = spans[i][1]; }
            }
            return pills;
        }

        static void Apply(IntPtr bar, List<RECT> pills)
        {
            if (pills.Count == 0) { Native.SetWindowRgn(bar, IntPtr.Zero, true); return; }
            IntPtr all = Native.CreateRectRgn(0, 0, 0, 0);
            foreach (var p in pills)
            {
                int h = p.Bottom - p.Top, rad = Radius > 0 ? Radius * 2 : h;
                IntPtr one = Native.CreateRoundRectRgn(p.Left, p.Top, p.Right + 1, p.Bottom + 1, rad, rad);
                Native.CombineRgn(all, all, one, 2 );
                Native.DeleteObject(one);
            }
            if (Native.SetWindowRgn(bar, all, true) == 0) Native.DeleteObject(all);
        }

        static bool HasRegion(IntPtr bar)
        {
            IntPtr r = Native.CreateRectRgn(0, 0, 0, 0);
            int type = Native.GetWindowRgn(bar, r);
            Native.DeleteObject(r);
            return type > 1;
        }

        static bool Same(List<RECT> a, List<RECT> b)
        {
            if (a == null || a.Count != b.Count) return false;
            for (int i = 0; i < a.Count; i++)
                if (Math.Abs(a[i].Left - b[i].Left) > 1 || Math.Abs(a[i].Right - b[i].Right) > 1 || a[i].Top != b[i].Top || a[i].Bottom != b[i].Bottom) return false;
            return true;
        }

        static string lastPrint = "";
        static DateTime lastFull = DateTime.MinValue;
        static string Fingerprint()
        {
            int n = 0;
            Native.EnumWindows((h, l) => {
                if (Native.IsWindowVisible(h) && Native.GetWindow(h, 4 ) == IntPtr.Zero && (Native.GetWindowLong(h, -20) & 0x80 ) == 0) n++;
                return true;
            }, IntPtr.Zero);
            var sb = new StringBuilder(n.ToString());
            foreach (var bar in Bars()) { RECT r; Native.GetWindowRect(bar, out r); sb.Append('|').Append(r.Left).Append(',').Append(r.Top).Append(',').Append(r.Right).Append(',').Append(r.Bottom); }
            return sb.ToString();
        }

        public static string Tick()
        {
            if (!On) return "";
            Native.PerMonitor();
            string print = Fingerprint();
            bool regionLost = false;
            foreach (var bar in Bars()) { List<RECT> had; if (shown.TryGetValue(bar, out had) && had.Count > 0 && !HasRegion(bar)) regionLost = true; }
            if (print == lastPrint && !regionLost && (DateTime.Now - lastFull).TotalSeconds < 15) return "same";
            lastPrint = print;
            lastFull = DateTime.Now;
            if (!regionLost) Thread.Sleep(120);
            int n = 0;
            foreach (var bar in Bars())
            {
                RECT wr;
                if (!Native.GetWindowRect(bar, out wr)) continue;
                List<RECT> want;
                try { want = Target(bar, wr); } catch { continue; }
                List<RECT> had;
                shown.TryGetValue(bar, out had);
                if (had != null && !HasRegion(bar)) had = null;
                if (Same(had, want)) { n += want.Count; continue; }
                if (had != null && had.Count == want.Count && want.Count > 0)
                {
                    for (int f = 1; f <= 8; f++)
                    {
                        double t = f / 8.0; t = 1 - Math.Pow(1 - t, 3);
                        var mid = new List<RECT>();
                        for (int i = 0; i < want.Count; i++)
                            mid.Add(new RECT {
                                Left = (int)(had[i].Left + (want[i].Left - had[i].Left) * t), Right = (int)(had[i].Right + (want[i].Right - had[i].Right) * t),
                                Top = want[i].Top, Bottom = want[i].Bottom });
                        Apply(bar, mid);
                        Thread.Sleep(16);
                    }
                }
                else Apply(bar, want);
                shown[bar] = want;
                n += want.Count;
            }
            return n.ToString();
        }

        public static void Restore()
        {
            foreach (var bar in Bars()) Native.SetWindowRgn(bar, IntPtr.Zero, true);
            foreach (var bar in shown.Keys) if (Native.IsWindow(bar)) Native.SetWindowRgn(bar, IntPtr.Zero, true);
            shown.Clear();
        }
    }
}
