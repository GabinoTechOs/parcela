# Vídeo y sonido de un Edge propio (perfil aparte) mientras está oculto.
$ErrorActionPreference='Stop'
$d="$PSScriptRoot\..\target\debug\examples"
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class V{ delegate bool F(IntPtr h,IntPtr l);[DllImport("user32.dll")]static extern bool EnumWindows(F f,IntPtr l);[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern int GetWindowText(IntPtr h,StringBuilder s,int n);[DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
public static string T(IntPtr h){var s=new StringBuilder(300);GetWindowText(h,s,300);return s.ToString();}
public static void Cerrar(IntPtr h){PostMessage(h,0x10,IntPtr.Zero,IntPtr.Zero);}
public static IntPtr Busca(string p){IntPtr r=IntPtr.Zero;EnumWindows((h,l)=>{if(T(h).StartsWith(p)){r=h;return false;}return true;},IntPtr.Zero);return r;}}
'@
$perfil="$env:TEMP\edge-prueba-$PID"
$edge="${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$url='file:///'+((Resolve-Path "$PSScriptRoot\video.html").Path -replace '\\','/')
Start-Process $edge "--user-data-dir=`"$perfil`" --no-first-run --no-default-browser-check --autoplay-policy=no-user-gesture-required --window-position=250,250 --window-size=500,400 --app=$url"
$h=[IntPtr]::Zero; for($i=0;$i -lt 60 -and $h -eq [IntPtr]::Zero;$i++){Start-Sleep -m 250;$h=[V]::Busca('VIDEO')}
if($h -eq [IntPtr]::Zero){throw 'Edge no abrió'}
try{ Start-Sleep 2
 foreach($m in 'nada','hide','cloak','fuera'){ $null=& "$d\comparar.exe" $h $m si; Start-Sleep 1; $a=[V]::T($h); Start-Sleep 4; $b=[V]::T($h); "$m`n   $a`n   $b"; $null=& "$d\comparar.exe" $h $m no; Start-Sleep 1 }
 $a=[V]::T($h);Start-Sleep 2;"al volver`n   $a`n   $([V]::T($h))"
}finally{ [V]::Cerrar($h); Start-Sleep 2; Remove-Item $perfil -Recurse -Force -ErrorAction SilentlyContinue }
