using System;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.NetworkInformation;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

partial class Bridge {
 static readonly DispatcherTimer pingTimer=new DispatcherTimer();
 static readonly string pingFile=Path.Combine(gameDir,"ping.ini");
 static int revision;
 static bool measuring, pending, started, customConfirmed;
 static string baselineHost="";
 static long? baseline;
 static int Target {get{return El<ComboBox>("PingTarget").SelectedIndex;}}
 static bool Automatic {get{return El<CheckBox>("AutoPing").IsChecked==true;}}
 static bool CanRepeat {get{return Automatic&&El<Border>("Latency").Visibility==Visibility.Visible&&(Target!=3||customConfirmed);}}
 static void PingInterval(){
  int rate=activeRule!=null?activeRule.Seconds:ui.TickRate;
  pingTimer.Interval=TimeSpan.FromSeconds(rate);
  El<CheckBox>("AutoPing").Content=Automatic?"Авто · "+rate+" с":"Авто выкл.";
  El<CheckBox>("MonitorAuto").IsChecked=Automatic;
  Label("AutoNote",!Automatic?"Только кнопка «Измерить». Автозамер выключен и для игр.":!CanRepeat?"Автозамер на паузе. Покажите карточку пинга и проверьте адрес.":"Следующий замер через "+rate+" с после предыдущего.");
 }
 static void SetAutomatic(bool enable){
  El<CheckBox>("AutoPing").IsChecked=enable;
  PingInterval();StorePing();RestartPing();
  if(!enable){history.Clear();DrawHistory();baseline=null;}
 }
 static void StorePing(){
#if !PREVIEW
  try{
   Directory.CreateDirectory(gameDir);
   File.WriteAllText(pingFile,(Automatic?"1":"0")+","+(Target==3?0:Target)+","+(Target==3&&customConfirmed?El<TextBox>("Ip").Text.Trim():""));
  }catch(Exception e){Error(e);}
#endif
 }
 static bool ValidHost(string ip){
  IPAddress a;
  return IPAddress.TryParse(ip,out a)&&a.AddressFamily==System.Net.Sockets.AddressFamily.InterNetwork&&a.ToString()==ip&&a.GetAddressBytes()[0]<224&&a.GetAddressBytes()[0]!=0;
 }
 static void InitPing(){
  var box=El<ComboBox>("PingTarget");
  var auto=El<CheckBox>("AutoPing");
  var input=El<TextBox>("Ip");
  box.SelectedIndex=0;auto.IsChecked=true;
#if !PREVIEW
  try{
   var parts=File.ReadAllText(pingFile).Split(',');
   int index;
   if(parts.Length==3&&Int32.TryParse(parts[1],out index)&&index>=0&&index<=2){
    auto.IsChecked=parts[0]=="1";box.SelectedIndex=index;
    if(ValidHost(parts[2])){input.Text=parts[2];box.SelectedIndex=3;customConfirmed=true;}
   }
  }catch(IOException){}catch(UnauthorizedAccessException){}
#endif
  Visible("CustomPing",Target==3);
  PingInterval();
  pingTimer.Tick+=(o,e)=>{if(CanRepeat&&!measuring)RunPing();};
  box.SelectionChanged+=(o,e)=>{
   history.Clear();DrawHistory();customConfirmed=false;baseline=null;
   Visible("CustomPing",Target==3);
   StorePing();RestartPing();
   if(Target==3)input.Focus();
  };
  input.TextChanged+=(o,e)=>{customConfirmed=false;RestartPing();};
  input.KeyDown+=(o,e)=>{if(e.Key==System.Windows.Input.Key.Enter){ManualPing();e.Handled=true;}};
  Btn("Test").Click+=(o,e)=>ManualPing();
  auto.Click+=(o,e)=>SetAutomatic(auto.IsChecked==true);
  El<CheckBox>("MonitorAuto").Click+=(o,e)=>SetAutomatic(El<CheckBox>("MonitorAuto").IsChecked==true);
  El<Border>("Latency").IsVisibleChanged+=(o,e)=>{if(started)RestartPing();};
  win.Closed+=(o,e)=>{started=false;revision++;pending=false;pingTimer.Stop();};
 }
 static void StartPing(){
#if !PREVIEW
  started=true;RestartPing();
#endif
 }
 static void RestartPing(){
  pingTimer.Stop();revision++;pending=false;PingInterval();
  if(!started)return;
  Label("PingValue","— мс",dim);
  if(CanRepeat)RunPing();
  else Label("Result",Target==3&&!customConfirmed?"Укажите адрес и нажмите «Измерить».":"Нажмите «Измерить» для разовой проверки.",dim);
 }
 static void ManualPing(){
  if(Target==3){
   if(!ValidHost(El<TextBox>("Ip").Text.Trim())){Label("Result","Проверьте IPv4 или выберите «Интернет · автовыбор».",amber);return;}
   customConfirmed=true;PingInterval();StorePing();
  }
  RunPing();
 }
 static async void RunPing(){await MeasureOnce();}
 static async Task MeasureOnce(){
  if(measuring){pending=true;return;}
  measuring=true;pingTimer.Stop();Btn("Test").IsEnabled=false;
  int token=revision;
  try{
   var targets=Target==0?new[]{"1.1.1.1","8.8.8.8"}:new[]{Target==1?"1.1.1.1":Target==2?"8.8.8.8":El<TextBox>("Ip").Text.Trim()};
   foreach(string ip in targets){
    string name=ip=="1.1.1.1"?"Cloudflare":ip=="8.8.8.8"?"Google":ip;
    string via=Via(ip);
    Label("Result",name+"  ·  Измеряю…",dim);
    long? value=await Probe(ip,token);
    if(token!=revision)return;
    if(!value.HasValue){if(ip==targets.Last())Record(ip,name,sentCount,new long[0],DateTime.UtcNow);continue;}
    if(Via(ip)!=via){Label("Result","Маршрут изменился. Повторите замер.",amber);Label("PingValue","— мс",dim);return;}
    Record(ip,name,sentCount,received.ToArray(),DateTime.UtcNow);
    ShowPing(ip,name,via,value.Value,DateTime.Now.ToString("HH:mm:ss"));
    return;
   }
   Label("PingValue","— мс",dim);
   Label("Result","Нет ответа на ping. Сеть может блокировать ICMP.",amber);
  }catch(Exception e){if(token==revision){Label("PingValue","— мс",dim);Label("Result",e.Message,amber);}}
  finally{
   measuring=false;Btn("Test").IsEnabled=true;
   if(pending){pending=false;RunPing();}
   else if(started&&CanRepeat)pingTimer.Start();
  }
 }
 static void ShowPing(string host,string name,string via,long value,string time){
  if(!inGame){baseline=value;baselineHost=host;}
  string diff=inGame&&baseline.HasValue&&baselineHost==host?"  ·  до игры "+baseline+" мс":"";
  Label("PingValue",value+" мс",ui.Accent);
  Label("Result",name+"  ·  "+via+"  ·  "+time+diff,dim);
 }
 static async Task<long?> Probe(string ip,int token){
  received.Clear();sentCount=0;
#if PREVIEW
  if(ip=="1.1.1.1")return null;
  if(ip=="8.8.8.8")return 38;
#endif
  int replies=0;long sum=0;
  int count=cfg.Samples,timeout=cfg.Timeout;
  using(var ping=new Ping()){
   for(int i=0;i<count&&revision==token;i++){
    try{
     sentCount++;var r=await ping.SendPingAsync(IPAddress.Parse(ip),timeout);
     if(r.Status==IPStatus.Success){replies++;received.Add(r.RoundtripTime);sum+=r.RoundtripTime;}
    }catch(PingException){break;}
   }
  }
  return replies==0?(long?)null:sum/replies;
 }
#if PREVIEW
 static async Task TestPing(){
  if(!CanRepeat||Target!=0||ValidHost("wrong")||ValidHost("255.255.255.255"))throw new Exception("ping defaults");
  var ms=await Probe("127.0.0.1",revision);
  if(!ms.HasValue)throw new Exception("loopback");
  El<ComboBox>("PingTarget").SelectedIndex=3;
  if(CanRepeat)throw new Exception("custom address");
  El<ComboBox>("PingTarget").SelectedIndex=0;
  await MeasureOnce();
  if(!El<TextBlock>("Result").Text.StartsWith("Google")||El<TextBlock>("PingValue").Text!="38 мс")throw new Exception("fallback");
  started=true;SetAutomatic(false);int checkpoint=revision;
  activeRule=new Rule{Seconds=8};RestartPing();activeRule=null;
  if(CanRepeat||pingTimer.IsEnabled||measuring||pending||revision==checkpoint||El<CheckBox>("MonitorAuto").IsChecked!=false)throw new Exception("pause in game");
  await MeasureOnce();
  if(pingTimer.IsEnabled||El<TextBlock>("PingValue").Text!="38 мс")throw new Exception("manual only");
  started=false;SetAutomatic(true);
  ShowPing("1.1.1.1","Cloudflare","Wi-Fi",24,"18:42:05");
  Console.WriteLine("OK: ping defaults, manual address, pause, simulated fallback and loopback");
 }
#endif
}
