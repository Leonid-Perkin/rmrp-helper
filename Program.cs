using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

namespace RMRPApplication
{
    static class Program
    {
        [DllImport("user32.dll")]
        private static extern bool RegisterHotKey(IntPtr hWnd, int id, uint fsModifiers, uint vk);

        [DllImport("user32.dll")]
        private static extern bool UnregisterHotKey(IntPtr hWnd, int id);

        [DllImport("user32.dll")]
        private static extern bool SetForegroundWindow(IntPtr hWnd);

        [DllImport("user32.dll")]
        private static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);

        [DllImport("user32.dll")]
        private static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);

        [DllImport("user32.dll")]
        private static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);

        private delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

        private static readonly IntPtr HWND_TOPMOST = new IntPtr(-1);
        private static readonly IntPtr HWND_NOTOPMOST = new IntPtr(-2);

        private const uint SWP_NOMOVE = 0x0002;
        private const uint SWP_NOSIZE = 0x0001;

        private const int SW_MINIMIZE = 6;
        private const int SW_RESTORE = 9;

        private const int HOTKEY_ID = 9000;
        private static uint currentVk = 0x79;

        private static Mutex singleInstanceMutex;
        private static IntPtr targetHwnd = IntPtr.Zero;
        private static bool isTopMost = false;
        private static bool isVisible = true;
        private static bool isMiniWindow = false;

        [STAThread]
        static void Main()
        {
            bool createdNew;
            singleInstanceMutex = new Mutex(true, "RMRP_Helper_SingleApp_Final_v9", out createdNew);
            if (!createdNew)
            {
                IntPtr existingHwnd = FindAppWindow();
                if (existingHwnd != IntPtr.Zero)
                {
                    ShowWindow(existingHwnd, SW_RESTORE);
                    SetForegroundWindow(existingHwnd);
                }
                return;
            }

            EnsureFilesExtracted();

            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            Application.Run(new MiniSupervisorForm());

            singleInstanceMutex.ReleaseMutex();
        }

        private static string GetAppDataDir()
        {
            string appData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            string dir = Path.Combine(appData, "RMRP-helper");
            if (!Directory.Exists(dir))
            {
                Directory.CreateDirectory(dir);
            }
            return dir;
        }

        private static void EnsureFilesExtracted()
        {
            string targetDir = GetAppDataDir();
            var assembly = Assembly.GetExecutingAssembly();
            string[] files = new string[] { "index.html", "styles.css", "app.js", "rmrp_data.js" };

            foreach (var file in files)
            {
                string targetPath = Path.Combine(targetDir, file);

                string localFile = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, file);
                if (File.Exists(localFile))
                {
                    try
                    {
                        File.Copy(localFile, targetPath, true);
                        continue;
                    }
                    catch { }
                }

                try
                {
                    using (var stream = assembly.GetManifestResourceStream(file))
                    {
                        if (stream != null)
                        {
                            using (var fs = new FileStream(targetPath, FileMode.Create, FileAccess.Write))
                            {
                                stream.CopyTo(fs);
                            }
                        }
                    }
                }
                catch { }
            }
        }

        public class MiniSupervisorForm : Form
        {
            private NotifyIcon trayIcon;
            private System.Windows.Forms.Timer monitorTimer;
            private string lastRegisteredKey = "F10";
            private int lastWidth = 0;
            private int lastHeight = 0;

            public MiniSupervisorForm()
            {
                this.WindowState = FormWindowState.Minimized;
                this.ShowInTaskbar = false;
                this.FormBorderStyle = FormBorderStyle.None;
                this.Size = new Size(0, 0);

                InitTray();
                LaunchMiniApp();
                RegisterKey("F10");

                monitorTimer = new System.Windows.Forms.Timer();
                monitorTimer.Interval = 200;
                monitorTimer.Tick += MonitorTimer_Tick;
                monitorTimer.Start();
            }

            private void InitTray()
            {
                trayIcon = new NotifyIcon();
                trayIcon.Text = "RMRP-helper";

                string icoPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "app.ico");
                if (File.Exists(icoPath))
                {
                    try { trayIcon.Icon = new Icon(icoPath); }
                    catch { trayIcon.Icon = SystemIcons.Application; }
                }
                else
                {
                    trayIcon.Icon = SystemIcons.Application;
                }

                ContextMenuStrip menu = new ContextMenuStrip();
                menu.Items.Add("🔍 Открыть / Скрыть", null, (s, e) => ToggleVisibility());
                menu.Items.Add("📌 Закрепить поверх окон", null, (s, e) => ToggleTopMost());
                menu.Items.Add(new ToolStripSeparator());
                menu.Items.Add("❌ Выход", null, (s, e) => ExitApp());

                trayIcon.ContextMenuStrip = menu;
                trayIcon.Visible = true;
                trayIcon.DoubleClick += (s, e) => ToggleVisibility();
            }

            private void RegisterKey(string keyName)
            {
                uint vk = 0x79; // F10
                switch (keyName.ToUpper().Trim())
                {
                    case "F1": vk = 0x70; break;
                    case "F2": vk = 0x71; break;
                    case "F3": vk = 0x72; break;
                    case "F4": vk = 0x73; break;
                    case "F5": vk = 0x74; break;
                    case "F6": vk = 0x75; break;
                    case "F7": vk = 0x76; break;
                    case "F8": vk = 0x77; break;
                    case "F9": vk = 0x78; break;
                    case "F10": vk = 0x79; break;
                    case "F11": vk = 0x7A; break;
                    case "F12": vk = 0x7B; break;
                }

                UnregisterHotKey(this.Handle, HOTKEY_ID);
                currentVk = vk;
                RegisterHotKey(this.Handle, HOTKEY_ID, 0, vk);
                lastRegisteredKey = keyName;

                if (trayIcon != null)
                {
                    trayIcon.Text = "RMRP-helper (" + keyName + ")";
                }
            }

            private void LaunchMiniApp()
            {
                string targetDir = GetAppDataDir();
                string htmlPath = Path.Combine(targetDir, "index.html");
                if (!File.Exists(htmlPath))
                {
                    htmlPath = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "index.html");
                }
                if (!File.Exists(htmlPath)) return;

                string edgePath = @"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
                if (!File.Exists(edgePath)) edgePath = @"C:\Program Files\Microsoft\Edge\Application\msedge.exe";

                try
                {
                    if (File.Exists(edgePath))
                    {
                        var psi = new ProcessStartInfo
                        {
                            FileName = edgePath,
                            Arguments = string.Format("--app=\"file:///{0}\" --window-size=1280,820", htmlPath.Replace('\\', '/')),
                            UseShellExecute = false
                        };
                        Process.Start(psi);
                    }
                    else
                    {
                        Process.Start(htmlPath);
                    }
                }
                catch { }
            }

            protected override void WndProc(ref Message m)
            {
                const int WM_HOTKEY = 0x0312;
                if (m.Msg == WM_HOTKEY && m.WParam.ToInt32() == HOTKEY_ID)
                {
                    ToggleVisibility();
                }
                base.WndProc(ref m);
            }

            private void MonitorTimer_Tick(object sender, EventArgs e)
            {
                targetHwnd = FindAppWindow();
                if (targetHwnd != IntPtr.Zero)
                {
                    var sb = new System.Text.StringBuilder(256);
                    GetWindowText(targetHwnd, sb, 256);
                    string title = sb.ToString();

                    if (title.Contains("[MODE:MINI]") && !isMiniWindow)
                    {
                        isMiniWindow = true;
                        SetWindowPos(targetHwnd, IntPtr.Zero, 0, 0, 640, 750, SWP_NOMOVE);
                    }
                    else if (title.Contains("[MODE:FULL]") && isMiniWindow)
                    {
                        isMiniWindow = false;
                        SetWindowPos(targetHwnd, IntPtr.Zero, 0, 0, 1280, 820, SWP_NOMOVE);
                    }

                    int hkIdx = title.IndexOf("HK:");
                    if (hkIdx >= 0)
                    {
                        int endIdx = title.IndexOf("]", hkIdx);
                        if (endIdx > hkIdx)
                        {
                            string newKey = title.Substring(hkIdx + 3, endIdx - (hkIdx + 3)).Trim();
                            if (newKey != lastRegisteredKey)
                            {
                                RegisterKey(newKey);
                            }
                        }
                    }

                    bool shouldBePinned = title.Contains("PINNED") || isTopMost;
                    SetWindowPos(targetHwnd, shouldBePinned ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                }
            }

            private void ToggleVisibility()
            {
                if (targetHwnd == IntPtr.Zero || !IsWindow(targetHwnd))
                {
                    targetHwnd = FindAppWindow();
                }

                if (targetHwnd == IntPtr.Zero)
                {
                    LaunchMiniApp();
                    return;
                }

                if (isVisible)
                {
                    ShowWindow(targetHwnd, SW_MINIMIZE);
                    isVisible = false;
                }
                else
                {
                    ShowWindow(targetHwnd, SW_RESTORE);
                    SetForegroundWindow(targetHwnd);
                    isVisible = true;
                }
            }

            private void ToggleTopMost()
            {
                isTopMost = !isTopMost;
                if (targetHwnd != IntPtr.Zero)
                {
                    SetWindowPos(targetHwnd, isTopMost ? HWND_TOPMOST : HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                }
            }

            private void ExitApp()
            {
                UnregisterHotKey(this.Handle, HOTKEY_ID);
                if (trayIcon != null)
                {
                    trayIcon.Visible = false;
                    trayIcon.Dispose();
                }

                if (targetHwnd != IntPtr.Zero)
                {
                    const int WM_CLOSE = 0x0010;
                    SendMessage(targetHwnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
                }

                Application.Exit();
            }

            [DllImport("user32.dll", CharSet = CharSet.Auto)]
            private static extern IntPtr SendMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);

            [DllImport("user32.dll")]
            private static extern bool IsWindow(IntPtr hWnd);
        }

        public static IntPtr FindAppWindow()
        {
            IntPtr found = IntPtr.Zero;
            EnumWindows((hWnd, lParam) =>
            {
                int len = GetWindowTextLength(hWnd);
                if (len > 0)
                {
                    var sb = new System.Text.StringBuilder(len + 1);
                    GetWindowText(hWnd, sb, sb.Capacity);
                    string title = sb.ToString();
                    if ((title.Contains("База Законов") || title.Contains("RMRP-helper")) && !title.Contains("GDI+"))
                    {
                        found = hWnd;
                        return false;
                    }
                }
                return true;
            }, IntPtr.Zero);

            return found;
        }

        [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
        private static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder lpString, int nMaxCount);

        [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
        private static extern int GetWindowTextLength(IntPtr hWnd);
    }
}
