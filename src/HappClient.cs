using System;
using System.IO;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Windows;
partial class Bridge {
 static bool connecting;
 static string ConnectLabel(bool ready,bool waiting){
   return waiting?"Подключение…":ready?(cfg.UseHttp?"HTTP-порт открыт":"SOCKS5 активен"):cfg.Kind==0?"Подключить Happ":cfg.Happ==""?"Проверить порт":"Запустить и проверить";
 }
 static void SetConnect(bool ready){
  var b=Btn("ConnectHapp");
  b.Content=ConnectLabel(ready,connecting);
  b.IsEnabled=!ready&&!connecting;
  b.Background=Ink(ready?"#75E9D1":palette==4?"#F4F4F4":"#DCF5FF");
  b.ToolTip=cfg.Name+" · "+Protocol+" · 127.0.0.1:"+(cfg.UseHttp?cfg.HttpPort:cfg.SocksPort);
 }
 static void SendHapp(string link){
  if(cfg.Kind!=0||!IsHapp(clientPath))link="";
  if(!File.Exists(clientPath))throw new FileNotFoundException("Выберите файл клиента в подключениях.",clientPath);
  using(var p=Process.Start(new ProcessStartInfo(clientPath,link){WorkingDirectory=Path.GetDirectoryName(clientPath),UseShellExecute=true})){}
 }
 static async Task ConnectHapp(bool chat=false){
  if(connecting||cfg.Kind==2)return;
  connecting=true;SetConnect(false);
  bool ok=false;
  try{
   ok=await Task.Run(()=>Ready(chat));
   if(ok)return;
   if(clientPath=="")throw new Exception("Порт закрыт. Подключитесь в клиенте и проверьте настройки портов.");
   SendHapp("happ://connect");
   for(int i=0;i<cfg.Wait*1000/600&&win.IsVisible;i++){
    await Task.Delay(600);
    ok=await Task.Run(()=>Ready(chat));
    if(ok)return;
   }
   if(win.IsVisible)MessageBox.Show(win,""+cfg.Name+" · "+(chat?"HTTP":Protocol)+" не отвечает. Проверьте подключение и порт.","Flux Game");
  }catch(Exception e){Error(e);}
  finally{connecting=false;SetConnect(ok&&(!chat||cfg.UseHttp));if(chat&&!cfg.UseHttp)RefreshService();}
 }
 static async void RefreshService(){await Update();}
 static async Task QuickChat(){
  if(cfg.Kind==2||!Btn("QuickChat").IsEnabled)return;
  const bool chat=true;
  Btn("QuickChat").IsEnabled=Btn("DesktopChat").IsEnabled=false;
  try{
   if(Running("ChatGPT")){
    foreach(var p in Process.GetProcessesByName("ChatGPT"))using(p){
     if(p.MainWindowHandle==IntPtr.Zero)continue;
     ShowWindow(p.MainWindowHandle,9);SetForegroundWindow(p.MainWindowHandle);
     Label("Socks","ChatGPT уже открыт · маршрут не менялся",dim);
     return;
    }
    ChatLaunch(false);return;
   }
   Label("QuickLabel","Проверяю HTTP…");
   if(!await Task.Run(()=>Ready(chat))){
    Label("QuickLabel","Жду прокси…");
    if(!connecting)await ConnectHapp(true);
    else for(int i=0;i<cfg.Wait*4+10&&connecting;i++)await Task.Delay(250);
    if(!await Task.Run(()=>Ready(chat)))return;
   }
   ChatLaunch(false);
  }catch(Exception e){Error(e);}
  finally{Label("QuickLabel","ChatGPT через прокси");Btn("QuickChat").IsEnabled=Btn("DesktopChat").IsEnabled=true;}
 }
 static void InitHapp(){
  ApplyService();
  Btn("QuickChat").Click+=async(o,e)=>await QuickChat();
  Btn("OpenHapp").Click+=(o,e)=>{try{SendHapp("happ://open");}catch(Exception ex){Error(ex);}};
  Btn("ConnectHapp").Click+=async(o,e)=>{await ConnectHapp();await Update();};
  Btn("ConnectHapp").IsEnabled=false;
#if !PREVIEW
  if(cfg.AutoOpen&&!cfg.AutoConnect&&!Running(Path.GetFileNameWithoutExtension(clientPath)))try{SendHapp("");}catch(Exception e){Error(e);}
#endif
 }
}
