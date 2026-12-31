using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Diagnostics;
using System.Net.Sockets;
using Microsoft.Win32;
partial class Bridge {
 static bool IsGlobal(){
  using(var k=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Internet Settings"))
   return k!=null&&(Convert.ToInt32(k.GetValue("ProxyEnable",0))!=0||!String.IsNullOrEmpty(k.GetValue("AutoConfigURL","").ToString()));
 }
 static void ChatLaunch(bool unused=true){
  try{
   if(Running("ChatGPT"))throw new Exception("Полностью закройте ChatGPT перед сменой прокси.");
   if(!File.Exists(cfg.Chat))throw new Exception("Укажите приложение ChatGPT в подключениях.");
   if(!Ready(true))throw new Exception("Проверьте HTTP-порт локального прокси.");
   string proxy="http://127.0.0.1:"+cfg.HttpPort;
   var info=new ProcessStartInfo(cfg.Chat,"--proxy-server="+proxy){UseShellExecute=false};
   foreach(var key in new[]{"HTTP_PROXY","HTTPS_PROXY","ALL_PROXY"})info.EnvironmentVariables[key]=proxy;
   info.EnvironmentVariables["NO_PROXY"]="localhost,127.0.0.1,::1";
   info.EnvironmentVariables["NODE_USE_ENV_PROXY"]="1";
   Process.Start(info);
  }catch(Exception e){MessageBox.Show(e.Message,"ChatGPT · "+cfg.Name);}
 }
 static void Panel(bool show){
  El<Border>("Apps").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsEnabled=!show;
  if(show){Label("Feedback",cfg.Kind==2?"Выбран только запуск VPN. Для прокси настройте локальные порты.":"Используется отдельный профиль. Закройте его окна перед сменой прокси.",dim);Btn("Dismiss").Focus();}
 }
 static void BrowserAction(bool proxy,bool chat){
  if(!File.Exists(cfg.Browser))throw new Exception("Укажите Chrome или Edge в подключениях.");
  if(proxy&&!Ready())throw new Exception("Проверьте профиль "+cfg.Name+" и локальный порт "+Protocol+".");
  string endpoint=cfg.UseHttp?"http://127.0.0.1:"+cfg.HttpPort:"socks5://127.0.0.1:"+cfg.SocksPort;
  string dir=Path.Combine(gameDir,proxy?"BrowserProxy":"BrowserDirect");
  string args="--user-data-dir=\""+dir+"\" --no-first-run "+(proxy?"--proxy-server="+endpoint:"--no-proxy-server")+(chat?" https://chatgpt.com/":"");
  Process.Start(new ProcessStartInfo(cfg.Browser,args){UseShellExecute=false});
 }
 static void Browse(bool proxy,bool chat){
  try{BrowserAction(proxy,chat);Label("Feedback","Запрос на запуск передан браузеру.",green);}
  catch(Exception e){Label("Feedback",e.Message,amber);}
 }
 static void BindPanel(){
  Btn("Chrome").Click+=(o,e)=>Panel(true);
  Btn("Dismiss").Click+=(o,e)=>Panel(false);
  Btn("Pin").Click+=(o,e)=>Browse(true,false);
  Btn("ClearProxy").Click+=(o,e)=>Browse(false,false);
  Btn("WebChat").Click+=(o,e)=>Browse(true,true);
  Btn("DesktopChat").Click+=async(o,e)=>await QuickChat();
 }
}
