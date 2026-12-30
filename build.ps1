$ErrorActionPreference="Stop"
Push-Location $PSScriptRoot
try {
$fw="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$refs=@("/r:$fw\WPF\PresentationFramework.dll","/r:$fw\WPF\PresentationCore.dll","/r:$fw\WPF\WindowsBase.dll","/r:System.Xaml.dll","/r:System.Web.Extensions.dll","/r:Microsoft.CSharp.dll")
New-Item -ItemType Directory -Force bin | Out-Null
Set-Location src
& "$fw\csc.exe" /nologo /target:winexe /win32icon:Flux.ico /out:..\bin\FluxGameCommunity.exe /codepage:65001 /resource:Main.xaml /resource:tide.png @refs *.cs
if($LASTEXITCODE){throw 'Build failed'}
& "$fw\csc.exe" /nologo /target:exe /define:PREVIEW /out:..\bin\Tests.exe /codepage:65001 /resource:Main.xaml /resource:tide.png @refs *.cs
if($LASTEXITCODE){throw 'Test build failed'}
Set-Location ..\bin
& .\Tests.exe
if($LASTEXITCODE){throw 'Tests failed'}
} finally { Pop-Location }
