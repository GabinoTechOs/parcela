# Graba un atajo en la ventana de ajustes y mira el menú de la bandeja. Sin ventanas del usuario.
$ErrorActionPreference='Stop'
$r="$PSScriptRoot\..\target"; $c="$env:TEMP\esc-interfaz"; $null=mkdir $c -Force
Add-Type -AssemblyName System.Drawing,UIAutomationClient,UIAutomationTypes
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class M{[DllImport("user32.dll")]public static extern bool SetProcessDpiAwarenessContext(IntPtr c);[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindow(string c,string t);[DllImport("user32.dll")]public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l);[DllImport("user32.dll")]public static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);public struct R{public int l,t,r,b;}[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);[DllImport("user32.dll")]public static extern IntPtr GetForegroundWindow();[DllImport("user32.dll")]public static extern void keybd_event(byte k,byte s,uint f,UIntPtr e);
public static void T(params byte[] k){foreach(var x in k)keybd_event(x,0,0,UIntPtr.Zero);System.Threading.Thread.Sleep(80);Array.Reverse(k);foreach(var x in k)keybd_event(x,0,2,UIntPtr.Zero);}}
'@
[void][M]::SetProcessDpiAwarenessContext([IntPtr]-4)
'0'|Set-Content "$c\solo.txt"
$env:ESCRITORIOS_PRUEBA='interfaz';$env:ESCRITORIOS_CARPETA=$c;$env:ESCRITORIOS_SOLO="$c\solo.txt"
$null=Start-Process "$r\debug\escritorios.exe" -WindowStyle Hidden
Start-Sleep 3
$n=[NullString]::Value
$h=[M]::FindWindow('EscritoriosBandejainterfaz',$n);$u=[M]::FindWindow($n,"Escritorios $([char]0xB7) Ajustesinterfaz")
[void][M]::SetForegroundWindow($u);Start-Sleep -m 400
$raiz=[Windows.Automation.AutomationElement]::FromHandle($u)
function Boton($n){$raiz.FindFirst('Descendants',(New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::NameProperty,$n)))}
function Graba($n,[byte[]]$k){ (Boton $n).GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke();Start-Sleep -m 500; if([M]::GetForegroundWindow() -ne $u){'sin foco';return}; [M]::T($k);Start-Sleep -m 600; ((Get-Content "$c\ajustes.json" -Raw|ConvertFrom-Json).atajos[0]|ConvertTo-Json -Compress) }
"inicial: Ctrl+Alt+izq"
"graba Ctrl+Alt+arriba: $(Graba "Ctrl + Alt + $([char]0x2190)" @(0x11,0x12,0x26))"
"rechaza Ctrl+Alt+2: $(Graba "Ctrl + Alt + $([char]0x2191)" @(0x11,0x12,0x32))"
$raiz.FindAll('Descendants',[Windows.Automation.Condition]::TrueCondition)|%{$_.Current.Name}|?{$_ -match 'AltGr'}
"rechaza repetido: $(Graba "Ctrl + Alt + $([char]0x2191)" @(0x11,0x12,0x27))"
$raiz.FindAll('Descendants',[Windows.Automation.Condition]::TrueCondition)|%{$_.Current.Name}|?{$_ -match 'Ya lo usa'}
[void][M]::SendMessage($u,0x10,0,0)
[void][M]::PostMessage($h,0x8001,0,0x205);Start-Sleep -m 700
$m=[M]::FindWindow('#32768',$n);"menu $m"
if($m -ne [IntPtr]::Zero){$q=New-Object M+R;[void][M]::GetWindowRect($m,[ref]$q);$b=New-Object Drawing.Bitmap ($q.r-$q.l),($q.b-$q.t);$g=[Drawing.Graphics]::FromImage($b);$g.CopyFromScreen($q.l,$q.t,0,0,$b.Size);$b.Save("$c\menu.png")}
[void][M]::PostMessage($h,0x1F,0,0);Start-Sleep -m 300
[void][M]::SendMessage($h,0x8002,7,0)
