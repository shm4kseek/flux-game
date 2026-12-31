using System;
using System.IO;
using System.Diagnostics;
using System.Threading;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Net;
using System.Net.NetworkInformation;
using System.Windows.Controls;

partial class Bridge {
 static bool inGame=false,transition=false;
 static string note="",lastIP="";
 static long? before;
 static async Task<long?> PingServer(string ip){
  long total=0;int replies=0;
  using(var ping=new Ping()){
   for(int i=0;i<cfg.Samples;i++)try{
    var r=await ping.SendPingAsync(IPAddress.Parse(ip),cfg.Timeout);
    if(r.Status==IPStatus.Success){total+=r.RoundtripTime;replies++;}
   }catch{}
  }
  return replies==0?(long?)null:total/replies;
 }
 static int sample;
 static async void Measure(){
  string ip=El<TextBox>("Ip").Text.Trim();IPAddress addr;
  if(!IPAddress.TryParse(ip,out addr)||addr.AddressFamily!=System.Net.Sockets.AddressFamily.InterNetwork||addr.ToString()!=ip){Label("Result","Введите IPv4 игрового сервера, например 123.45.67.89",amber);return;}
  if(lastIP!=ip){before=null;lastIP=ip;}
  int token=++sample;tested=true;
  try{
   string via=Via(ip);bool direct=inGame;
   Label("Result",via+"  ·  Измеряю задержку…",dim);
   var ms=await PingServer(ip);
   if(token!=sample||!tested||inGame!=direct)return;
   if(via!=Via(ip)){Label("Result","Маршрут изменился. Повторите проверку.",amber);return;}
   if(!direct)before=ms;
   string diff="";
   if(ms.HasValue&&before.HasValue&&direct)diff="  ·  до игры "+before+" мс  ·  "+(ms>before?"+":"")+(ms-before)+" мс";
   Label("Result",via+"  ·  "+(ms.HasValue?"Среднее "+ms+" мс"+diff:"Нет ответа на ICMP. Сервер может блокировать ping."),ms.HasValue?green:dim);
  }catch(Exception e){Label("Result",e.Message,amber);}
 }

 static async Task ChangeMode(bool enter){
  transition=true;note="";inGame=enter;
  try{
   if(enter){
    var errors=new System.Collections.Generic.List<string>();
    try{if(File.Exists(Path.Combine(gameDir,"start-zapret.flag")))StartZapret();}catch(Exception e){errors.Add(e.Message);}
    if(cfg.Kind!=2&&cfg.OpenChat&&!Running("ChatGPT"))await QuickChat();
    try{if(cfg.Kind!=2&&cfg.LaunchBrowser)BrowserAction(true,false);}catch(Exception e){errors.Add(e.Message);}
    note=String.Join(" · ",errors);
   }
   if(tested)Measure();
   if(IsGlobal()&&note.Length==0)note="Проверьте системный прокси";
  }catch(Exception e){note=e.Message;}
  finally{transition=false;}
  await Update();
 }
}
