# Compara las formas de ocultar una ventana ajena. Solo toca ventanas de prueba propias.
$ErrorActionPreference='Stop'
$d="$PSScriptRoot\..\target\debug\examples"
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public static class W{[DllImport("user32.dll")]public static extern IntPtr SendMessage(IntPtr h,uint m,IntPtr w,IntPtr l);}'
function EnBarra($texto){
  $raiz=[Windows.Automation.AutomationElement]::RootElement; $n=0
  foreach($c in 'Shell_TrayWnd','Shell_SecondaryTrayWnd'){
    foreach($b in $raiz.FindAll('Children',(New-Object Windows.Automation.PropertyCondition([Windows.Automation.AutomationElement]::ClassNameProperty,$c)))){
      foreach($e in $b.FindAll('Descendants',[Windows.Automation.Condition]::TrueCondition)){ if($e.Current.Name -like "*$texto*"){$n++} } } }
  $n }
$salida=[IO.Path]::GetTempFileName()
$p=Start-Process "$d\ventanas.exe" -ArgumentList 'PRUEBAnormal,200,200,420,160,normal','PRUEBAmin,300,300,420,160,min','PRUEBAmax,-1500,300,420,160,max' -PassThru -WindowStyle Hidden -RedirectStandardOutput $salida
Start-Sleep 1
$v=@(Get-Content $salida|%{,($_ -split ' ',2)})
try{
 "antes: botones en la barra $(EnBarra 'PRUEBA')"
 foreach($m in 'hide','cloak','dwm','fuera'){
  "== $m"
  foreach($x in $v){
   $l0=[W]::SendMessage([IntPtr][long]$x[0],0x8000,0,0); $o0=[W]::SendMessage([IntPtr][long]$x[0],0x8001,0,0)
   "$($x[1])  " + (& "$d\comparar.exe" $x[0] $m si)
   $o1=[W]::SendMessage([IntPtr][long]$x[0],0x8001,0,0)
   "   se entera el programa: $($o1-$o0) ; botones: $(EnBarra $x[1])"
   "   vuelve: " + (& "$d\comparar.exe" $x[0] $m no) + " ; botones: $(EnBarra $x[1])"
  } }
}finally{ Stop-Process -Id $p.Id }
