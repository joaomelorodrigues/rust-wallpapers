# Runs an installed Rust Wallpapers as a person would, on a desktop nobody minds, and takes pictures of
# it: the picker opens the first time, a click on a card changes the scene, and it stays light.
param([string]$Program, [string]$Pictures)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Pictures | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Text; using System.Collections.Generic; using System.Runtime.InteropServices;
public static class Win {
  public delegate bool Each(IntPtr w, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  public static IntPtr Find(string c) { return FindWindow(c, null); }
  [DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint a, uint b, IntPtr c, uint d);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr w, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr w, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr w, Each e, IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr w, uint m, IntPtr a, IntPtr b);
  [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageW")] public static extern IntPtr SendText(IntPtr w, uint m, IntPtr a, string b);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w, uint m, IntPtr a, IntPtr b);
  [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr w);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
  static string Read(Func<IntPtr, StringBuilder, int, int> f, IntPtr w) { var s = new StringBuilder(200); f(w, s, 200); return s.ToString(); }
  public static string Class(IntPtr w) { return Read(GetClassName, w); }
  public static IntPtr Child(IntPtr parent, string cls, string text) {
    IntPtr found = IntPtr.Zero;
    EnumChildWindows(parent, (w, l) => { if (Class(w) == cls && Read(GetWindowText, w).StartsWith(text)) { found = w; return false; } return true; }, IntPtr.Zero);
    return found;
  }
  public struct Area { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] static extern bool EnumWindows(Each e, IntPtr l);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr w);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, out Area a);
  [DllImport("user32.dll")] static extern long GetWindowLongPtrW(IntPtr w, int i);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr w, int a, out int v, int n);
  public static int Top(IntPtr w) { Area a; GetWindowRect(w, out a); return a.Top; }
  public static List<string> Big(int wide, int high) {
    var list = new List<string>();
    EnumWindows((w, l) => {
      Area a; int cloaked; GetWindowRect(w, out a); DwmGetWindowAttribute(w, 14, out cloaked, 4);
      if (IsWindowVisible(w) && !IsIconic(w) && a.Right - a.Left >= wide && a.Bottom - a.Top >= high)
        list.Add(Class(w) + " '" + Read(GetWindowText, w) + "' style " + GetWindowLongPtrW(w, -20).ToString("x") + " cloaked " + cloaked);
      return true; }, IntPtr.Zero);
    return list;
  }
  public static List<string> Tree(IntPtr parent) {
    var list = new List<string>();
    EnumChildWindows(parent, (w, l) => { list.Add(Class(w) + " in " + Class(GetParent(w)) + (IsWindowVisible(w) ? "" : " (hidden)")); return true; }, IntPtr.Zero);
    return list;
  }
}
'@
function Picture($name) {
  $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bitmap = New-Object System.Drawing.Bitmap $area.Width, $area.Height
  [System.Drawing.Graphics]::FromImage($bitmap).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
  $bitmap.Save("$Pictures\$name.png")
  return $bitmap
}
function Moved($one, $other) {
  $n = 0
  for ($x = 5; $x -lt $one.Width; $x += 7) { for ($y = 5; $y -lt $one.Height - 60; $y += 7) { if ($one.GetPixel($x, $y) -ne $other.GetPixel($x, $y)) { $n++ } } }
  return $n
}
function Colours($bitmap) {
  $seen = @{}
  for ($x = 5; $x -lt $bitmap.Width; $x += 13) { for ($y = 5; $y -lt $bitmap.Height - 60; $y += 11) { $seen[$bitmap.GetPixel($x, $y).ToArgb()] = 1 } }
  return $seen.Count
}

if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 8 }
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2
# These machines have animations off, and then a scene stands still.
[Win]::SystemParametersInfo(0x1043, 0, [IntPtr]1, 0) | Out-Null
$before = Colours (Picture 'before')
$app = Start-Process $Program -PassThru
Start-Sleep 6
Picture 'picker' | Out-Null
$picker = [Win]::Find('RustWallpapersPicker')
if ($picker -eq [IntPtr]::Zero) { throw 'the picker did not open the first time' }
$list = [Win]::Child($picker, 'RustWallpapersCards', '')
$last = [Win]::Child($picker, 'Button', 'Wolf Hill')
$high = [Win]::Top($last)
[Win]::SendMessage($list, 0x20A, [IntPtr](-120 * 20 * 65536), [IntPtr]::Zero) | Out-Null
Start-Sleep 1
"the wheel moved the cards by $($high - [Win]::Top($last))"
if ($high - [Win]::Top($last) -lt 50) { throw 'the wheel does not move the cards' }
Picture 'scrolled' | Out-Null
$slider = [Win]::Child($picker, 'msctls_trackbar32', '')
if ($slider -eq [IntPtr]::Zero) { throw 'no slider for the hour' }
# The key Home puts it at midnight.
[Win]::SendMessage($slider, 0x100, [IntPtr]0x24, [IntPtr]::Zero) | Out-Null
Start-Sleep 1
if ([Win]::SendMessage($slider, 0x400, [IntPtr]::Zero, [IntPtr]::Zero) -ne [IntPtr]::Zero) { throw 'the slider does not move' }
Picture 'midnight' | Out-Null
$search = [Win]::Child($picker, 'Edit', '')
if ($search -eq [IntPtr]::Zero) { throw 'no field to search in' }
[Win]::SendText($search, 0xC, [IntPtr]::Zero, 'legend of zelda') | Out-Null
Start-Sleep 1
Picture 'search' | Out-Null
if (-not [Win]::IsWindowVisible([Win]::Child($picker, 'Button', 'Master Sword'))) { throw 'the search does not find a game' }
if ([Win]::IsWindowVisible([Win]::Child($picker, 'Button', 'Dunes'))) { throw 'the search shows what it did not find' }
[Win]::SendText($search, 0xC, [IntPtr]::Zero, 'nothing like it') | Out-Null
Start-Sleep 1
Picture 'search-nothing' | Out-Null
$group = [Win]::Child($picker, 'Button', 'Landscapes')
[Win]::SendMessage($group, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
Start-Sleep 1
Picture 'landscapes' | Out-Null
foreach ($card in 'Dunes', 'Wolf Hill', 'Master Sword Pedestal') {
  $button = [Win]::Child($picker, 'Button', $card)
  if ($button -eq [IntPtr]::Zero) { throw "no card for $card" }
  [Win]::SendMessage($button, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
  Start-Sleep 2
  "kept: " + (Get-ItemProperty 'HKCU:\Software\Rust Wallpapers').scene
}
if ((Get-ItemProperty 'HKCU:\Software\Rust Wallpapers').scene -ne 'grove') { throw 'a click on a card did not change the scene' }
[Win]::PostMessage($picker, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
Start-Sleep 2
if ([Win]::Find('RustWallpapersPicker') -ne [IntPtr]::Zero) { throw 'the picker did not close' }
$desktop = Picture 'desktop'
$after = Colours $desktop
Start-Sleep 3
$moved = Moved $desktop (Picture 'desktop-later')
"windows as big as the screen:"; [Win]::Big(1000, 700)
"places that moved in 3 seconds: $moved"
"windows of the desktop:"; [Win]::Tree([Win]::Find('Progman'))
"colours on the desktop: $before before, $after after"
$app.Refresh()
if ($app.HasExited) { throw "it stopped, with $($app.ExitCode)" }
$start = $app.TotalProcessorTime; Start-Sleep 15; $app.Refresh()
"processor: {0:n1}% of one core; memory: {1:n0} MB" -f (($app.TotalProcessorTime - $start).TotalSeconds / 15 * 100), ($app.PrivateMemorySize64 / 1MB)

# Opened again, it only shows the picker.
Start-Process $Program -Wait
Start-Sleep 2
if ([Win]::Find('RustWallpapersPicker') -eq [IntPtr]::Zero) { throw 'the picker did not open again' }
if (@(Get-Process 'Rust Wallpapers').Count -ne 1) { throw 'it runs twice' }

# The desktop starts again, and it comes back to it.
[Win]::PostMessage([Win]::Find('RustWallpapersPicker'), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
Stop-Process -Name explorer -Force; Start-Sleep 10
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 8 }
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 3
$again = Colours (Picture 'after-explorer')
"colours after the desktop started again: $again"
if ($moved -lt 100) { throw 'the scene stands still' }
if ($after -lt 100) { throw 'the scene is not on the desktop' }
if ($again -lt 100) { throw 'the scene did not come back when the desktop started again' }
