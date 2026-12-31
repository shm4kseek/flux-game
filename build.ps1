$ErrorActionPreference="Stop"
Push-Location $PSScriptRoot
try {
$fw="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$refs=@("/r:$fw\WPF\PresentationFramework.dll","/r:$fw\WPF\PresentationCore.dll","/r:$fw\WPF\WindowsBase.dll","/r:System.Xaml.dll","/r:System.Web.Extensions.dll","/r:Microsoft.CSharp.dll","/r:System.Drawing.dll","/r:System.Windows.Forms.dll")
New-Item -ItemType Directory -Force bin | Out-Null
$writer=New-Object System.Resources.ResourceWriter("$PWD\bin\fonts.resources")
try {
 foreach($file in Get-ChildItem fonts -File){
  $stream=[IO.MemoryStream]::new([IO.File]::ReadAllBytes($file.FullName))
  $writer.AddResource("fonts/"+$file.Name.ToLowerInvariant(),$stream,$true)
 }
} finally { $writer.Dispose() }
Set-Location src
& "$fw\csc.exe" /nologo /target:winexe /win32icon:Flux.ico /out:..\bin\FluxGameCommunity.exe /codepage:65001 /resource:Main.xaml /resource:tide.png /resource:..\bin\fonts.resources,FluxGameCommunity.g.resources @refs *.cs
if($LASTEXITCODE){throw 'Build failed'}
& "$fw\csc.exe" /nologo /target:exe /define:PREVIEW /out:..\bin\Tests.exe /codepage:65001 /resource:Main.xaml /resource:tide.png /resource:..\bin\fonts.resources,Tests.g.resources @refs *.cs
if($LASTEXITCODE){throw 'Test build failed'}
Set-Location ..\bin
& .\Tests.exe
if($LASTEXITCODE){throw 'Tests failed'}
} finally { Pop-Location }
