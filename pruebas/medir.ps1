# Consumo en reposo de la versión final, con ventanas de prueba ocultas. Deja capturas en $env:TEMP\esc-medir.
param([int]$segundos=40)
$ErrorActionPreference='Stop'
$r="$PSScriptRoot\..\target"; $c="$env:TEMP\esc-medir"; Remove-Item $c -Recurse -Force -ErrorAction SilentlyContinue; $null=mkdir $c
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;using System.Runtime.InteropServices;
public static class M{[DllImport("user32.dll")]public static extern bool SetProcessDpiAwarenessContext(IntPtr c);[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr FindWindow(string c,string t);[DllImport("user32.dll")]public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l);public struct R{public int l,t,r,b;}[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool SetForegroundWindow(IntPtr h);[DllImport("user32.dll")]public static extern bool PrintWindow(IntPtr h,IntPtr dc,uint f);}
'@
[void][M]::SetProcessDpiAwarenessContext([IntPtr]-4)
$p=Start-Process "$r\debug\examples\ventanas.exe" -ArgumentList 'Aguno,300,300,420,180,normal','Bdos,800,300,420,180,normal' -PassThru -WindowStyle Hidden -RedirectStandardOutput "$c\v.txt"
Start-Sleep 1
(Get-Content "$c\v.txt"|%{($_ -split ' ')[0]}) -join ' ' | Set-Content "$c\solo.txt"
$env:ESCRITORIOS_PRUEBA='medir';$env:ESCRITORIOS_CARPETA=$c;$env:ESCRITORIOS_SOLO="$c\solo.txt"
$antes=@(Get-Process escritorios -ErrorAction SilentlyContinue|% Id)
$null=Start-Process "$r\release\escritorios.exe" -PassThru
Start-Sleep 3
$h=[M]::FindWindow('EscritoriosBandejamedir',[NullString]::Value)
$u=[M]::FindWindow([NullString]::Value,"Escritorios $([char]0xB7) Ajustesmedir")
"casa $h ajustes $u ocupados $([M]::SendMessage($h,0x8002,5,0))"
$q=New-Object M+R;[void][M]::GetWindowRect($u,[ref]$q)
$b=New-Object Drawing.Bitmap ($q.r-$q.l),($q.b-$q.t);$g=[Drawing.Graphics]::FromImage($b);$dc=$g.GetHdc();[void][M]::PrintWindow($u,$dc,2);$g.ReleaseHdc($dc);$b.Save("$c\ajustes.png")
[void][M]::SendMessage($u,0x10,0,0)
[void][M]::SendMessage($h,0x8003,1,1)
Start-Sleep -m 250
$b=New-Object Drawing.Bitmap 300,120;$g=[Drawing.Graphics]::FromImage($b);$g.CopyFromScreen(810,900,0,0,$b.Size);$b.Save("$c\indicador.png")
Start-Sleep 3
$mios=Get-Process escritorios|?{$_.Id -notin $antes}
$c0=@{};$mios|%{$c0[$_.Id]=$_.TotalProcessorTime.TotalMilliseconds}
Start-Sleep $segundos
$mios|%{$_.Refresh();"pid $($_.Id): CPU $([math]::Round(($_.TotalProcessorTime.TotalMilliseconds-$c0[$_.Id])/$segundos/10,3)) % de un nucleo; privada $([math]::Round($_.PrivateMemorySize64/1MB,1)) MB; en RAM $([math]::Round($_.WorkingSet64/1MB,1)) MB; asas $($_.HandleCount)"}
$res=$mios|sort PrivateMemorySize64 -Descending|select -First 1
foreach($i in 1..600){[void][M]::SendMessage($h,0x8003,1,$i%3)}
Start-Sleep 2;$res.Refresh();"tras 600 cambios: privada $([math]::Round($res.PrivateMemorySize64/1MB,1)) MB; asas $($res.HandleCount)"
foreach($i in 1..600){[void][M]::SendMessage($h,0x8003,1,$i%3)}
Start-Sleep 2;$res.Refresh();"tras 1200 cambios: privada $([math]::Round($res.PrivateMemorySize64/1MB,1)) MB; asas $($res.HandleCount)"
[void][M]::SendMessage($h,0x8002,7,0)
Start-Sleep 1
"quedan abiertos: $(@(Get-Process escritorios -ErrorAction SilentlyContinue|?{$_.Id -notin $antes}).Count)"
Stop-Process -Id $p.Id
