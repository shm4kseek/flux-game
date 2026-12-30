using System;
using System.IO;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Windows;
partial class Bridge {
 static bool connecting;
 static string ConnectLabel(bool ready,bool waiting){
   return waiting?"Подключение…":ready?"SOCKS5 активен":"Подключить Happ";
 }
 static void SetConnect(bool ready){
  var b=Btn("ConnectHapp");
  b.Content=ConnectLabel(ready,connecting);
  b.IsEnabled=!ready&&!connecting;
  b.Background=Ink(ready?"#75E9D1":palette==4?"#F4F4F4":"#DCF5FF");
  b.ToolTip=ready?"Локальный SOCKS5 отвечает":"Подключить выбранный сервер в Happ";
 }
 static void SendHapp(string link){
  if(!File.Exists(clientPath))throw new FileNotFoundException("Приложение Happ не найдено.",clientPath);
  using(var p=Process.Start(new ProcessStartInfo(clientPath,link){WorkingDirectory=Path.GetDirectoryName(clientPath),UseShellExecute=true})){}
 }
 static async Task ConnectHapp(){
  if(connecting)return;
  connecting=true;SetConnect(false);
  bool ok=false;
  try{
   ok=await Task.Run(()=>Socks());
   if(ok)return;
   SendHapp("happ://connect");
   for(int i=0;i<cfg.Wait*1000/600&&win.IsVisible;i++){
    await Task.Delay(600);
    ok=await Task.Run(()=>Socks());
    if(ok)return;
   }
   if(win.IsVisible)MessageBox.Show(win,"Happ пока не отвечает. Откройте клиент и проверьте, выбран ли доступный сервер.","Flux Game");
  }catch(Exception e){Error(e);}
  finally{connecting=false;SetConnect(ok);}
 }
 static async Task QuickChat(){
  if(!Btn("QuickChat").IsEnabled)return;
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
   Label("QuickLabel","Проверяю Happ…");
   if(!await Task.Run(()=>Socks())){
    Label("QuickLabel","Подключаю Happ…");
    if(!connecting)await ConnectHapp();
    else for(int i=0;i<cfg.Wait*4+10&&connecting;i++)await Task.Delay(250);
    if(!await Task.Run(()=>Socks()))return;
   }
   ChatLaunch(false);
  }catch(Exception e){Error(e);}
  finally{Label("QuickLabel","ChatGPT через Happ");Btn("QuickChat").IsEnabled=Btn("DesktopChat").IsEnabled=true;}
 }
 static void InitHapp(){
  Btn("QuickChat").Click+=async(o,e)=>await QuickChat();
  Btn("OpenHapp").Click+=(o,e)=>{try{SendHapp("happ://open");}catch(Exception ex){Error(ex);}};
  Btn("ConnectHapp").Click+=async(o,e)=>{await ConnectHapp();await Update();};
  Btn("ConnectHapp").IsEnabled=false;
#if !PREVIEW
  if(cfg.AutoOpen&&!Running("Happ"))try{SendHapp("");}catch(Exception e){Error(e);}
#endif
 }
}
