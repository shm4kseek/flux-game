using System;
using System.IO;
using System.Net;
using System.Net.NetworkInformation;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Markup;
using System.Windows.Controls;
using System.Windows.Threading;
using System.Reflection;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Linq;
using Microsoft.Win32;

partial class Bridge {
 [DllImport("iphlpapi.dll")] static extern uint GetBestInterface(uint address,out uint index);
 static Window win;
 static T El<T>(string id) where T:class{return win.FindName(id) as T;}
 static Button Btn(string id){return El<Button>(id);}
 static Brush Ink(string code){return (Brush)new BrushConverter().ConvertFromString(code);}
 static void Label(string id,string msg,string color=null){
  var e=El<TextBlock>(id);e.Text=id=="Summary"?msg.ToUpperInvariant():msg;if(color!=null)e.Foreground=Ink(color);
 }
 static string Via(string ip){
  uint index;
  if(GetBestInterface(BitConverter.ToUInt32(IPAddress.Parse(ip).GetAddressBytes(),0),out index)==0)
  foreach(var n in NetworkInterface.GetAllNetworkInterfaces()){
   try{if(n.Supports(NetworkInterfaceComponent.IPv4)&&n.GetIPProperties().GetIPv4Properties().Index==index)return n.Name;}catch(NetworkInformationException){}
  }
  return "нет маршрута";
 }
 static bool Physical(string name){
  return NetworkInterface.GetAllNetworkInterfaces().Any(n=>n.Name==name&&n.OperationalStatus==OperationalStatus.Up&&(n.NetworkInterfaceType==NetworkInterfaceType.Wireless80211||n.NetworkInterfaceType==NetworkInterfaceType.Ethernet)&&n.GetIPProperties().GatewayAddresses.Count>0&& !System.Text.RegularExpressions.Regex.IsMatch(n.Description+" "+n.Name,"VPN|Virtual|Tunnel|TAP|TUN|WireGuard|Radmin|Happ",System.Text.RegularExpressions.RegexOptions.IgnoreCase));
 }
 static bool FilterOff(){
  if(String.IsNullOrEmpty(folder))return false;
  var path=Path.Combine(folder,@"utils\game_filter.enabled");
  if(!Directory.Exists(Path.GetDirectoryName(path)))return false;
  return !File.Exists(path)||File.ReadAllLines(path).Where(v=>v.StartsWith("mode=")).LastOrDefault()=="mode=disabled";
 }
 class Snapshot{
  public string route;
  public bool tun,proxy,off,ready,active,valid,ok;
  public Snapshot(){
   var net=NetworkInterface.GetAllNetworkInterfaces();
   tun=net.Any(n=>n.OperationalStatus==OperationalStatus.Up && (n.Name+" "+n.Description).ToLowerInvariant().Contains("happ"));
   using(var k=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Internet Settings")){
    proxy=k!=null&&(Convert.ToInt32(k.GetValue("ProxyEnable",0))!=0||!String.IsNullOrEmpty(k.GetValue("AutoConfigURL","").ToString()));
   }
   route=Via("1.1.1.1");
   off=FilterOff();
   active=Active();valid=Verified();ok=Directory.Exists(folder);
   ready=Ready();
  }
 }
 const string amber="#FFD097",green="#86E9CF",dim="#B8C2D3";
 static bool busy;
 static async Task Update(){
  if(busy)return;
  busy=true;
  try{
   var prior=cfg;var s=await Task.Run(()=>new Snapshot());
   if(prior!=cfg)s=await Task.Run(()=>new Snapshot());
   bool direct=Physical(s.route);bool warning=(!direct||s.tun)||s.proxy||s.valid&&!s.off||s.route=="нет маршрута";
   El<System.Windows.Shapes.Ellipse>("Signal").Fill=Ink(warning?amber:green);
   physicalRoute=direct&&!s.proxy&&!s.tun;
   Label("Summary",s.proxy?"Системный прокси":s.tun?"Туннель Happ активен":physicalRoute?(health==""?(Automatic&&CanRepeat?"Проверка сети":"Сеть подключена"):health):s.route=="нет маршрута"?"Нет маршрута":"Проверьте маршрут");
   Label("Advice",s.tun?"Туннель Happ может влиять на игры. Проверьте режим клиента.":s.proxy?"Игровые лаунчеры могут использовать прокси Windows. Проверьте настройки Chrome и ChatGPT.":direct?"Контрольный маршрут идёт через сетевой адаптер. У игры маршрут может отличаться.":inGame&&Physical(s.route)?"Основной IPv4 идёт через провайдера. Проверьте настройки прокси. Проверьте пинг до сервера ниже.":s.tun?"Игры могут идти через VPN. Чтобы играть напрямую, отключите TUN в Happ.":s.proxy?"Некоторые приложения могут использовать системный прокси. Проверьте настройки Happ.":!s.off?"Проверьте настройки игрового фильтра в service.bat.":"Для разных серверов маршрут может отличаться.");
   Label("Route",""+s.route);
   El<TextBlock>("Route").ToolTip="Маршрут Windows до 1.1.1.1 через адаптер "+s.route;
   Label("Game",!s.valid?"":s.off?"Game Filter выключен":"Проверьте Game Filter",s.off?green:amber);
   Label("Zap",s.active?"Запущен · профиль неизвестен":!s.valid?"Подключения → профиль Zapret":!s.off&&cfg.RequireFilter?"Отключите Game Filter":"Zapret выключен",s.active?green:s.valid&&s.off?dim:amber);
   Btn("StopZap").Visibility=s.active?Visibility.Visible:Visibility.Collapsed;
   Btn("StartZap").Visibility=s.active?Visibility.Collapsed:Visibility.Visible;
   Btn("StartZap").IsEnabled=s.valid&&!s.active&&(s.off||!cfg.RequireFilter);
   Btn("StopZap").IsEnabled=(s.active)&&s.ok;
   if(!connecting)SetConnect(s.ready);
   Label("Socks",cfg.Name+" · "+(cfg.Kind==2?"только запуск":s.ready?(cfg.UseHttp?"HTTP-порт открыт":"SOCKS5 доступен"):Protocol+" недоступен"),cfg.Kind==2?dim:s.ready?green:amber);
   Label("Stamp","Обновлено в "+DateTime.Now.ToString("HH:mm:ss")+"");
  }catch(Exception e){
#if PREVIEW
   Console.WriteLine(e);
#endif
 Label("Stamp","Ошибка проверки — "+e.Message,amber);Btn("StartZap").IsEnabled=Btn("StopZap").IsEnabled=false;}
  finally{busy=false;}
 }
 static void Error(Exception e){MessageBox.Show(win,e.Message,"Flux",MessageBoxButton.OK,MessageBoxImage.Information);}
 static void Open(string exe,string args){
  try{Process.Start(new ProcessStartInfo(exe,args){UseShellExecute=true,WorkingDirectory=Path.GetDirectoryName(exe)});}
  catch(Exception e){Error(e);}
 }
 static async void ZapAction(bool remove){
  try{
   if(remove){Process.Start("explorer.exe","\""+folder+"\"");return;}
   StartZapret();
   await Task.Delay(1500);await Update();
  }catch(Exception e){Error(e);}
 }

 static void Landscape(){
 foreach(string n in new[]{"Tide"})using(var f=Assembly.GetExecutingAssembly().GetManifestResourceStream(n.ToLowerInvariant()+".png")){
 var b=new BitmapImage(); b.BeginInit();b.CacheOption=BitmapCacheOption.OnLoad;b.StreamSource=f;b.EndInit();b.Freeze();El<Image>(n).Source=b;}

 foreach(var key in new[]{"Services","Latency"}){
  var frame=El<Border>(key);
  var content=(Border)frame.Child;frame.Child=null;
  var layers=new Grid();frame.Child=layers;
  var behind=new Grid{IsHitTestVisible=false};
  var texture=new ImageBrush(El<Image>("Tide").Source){Stretch=Stretch.Fill,ViewboxUnits=BrushMappingMode.RelativeToBoundingBox};
  var frost=new Border{Margin=new Thickness(-18),Background=texture,Opacity=.48,Effect=new System.Windows.Media.Effects.BlurEffect{Radius=14}};
  textures.Add(texture);frosts.Add(frost);behind.Children.Add(frost);layers.Children.Add(behind);
  var glow=new RadialGradientBrush(Color.FromArgb(68,199,237,255),Color.FromArgb(0,200,230,255)){RadiusX=.34,RadiusY=1.1};
  var reflection=new Border{Background=glow,CornerRadius=new CornerRadius(25),IsHitTestVisible=false};
  lights.Add(reflection);layers.Children.Add(reflection);layers.Children.Add(content);
  Action fit=()=>{
   if(win.ActualWidth<10||behind.ActualWidth<10)return;
   var pos=behind.TranslatePoint(new Point(0,0),win);
   double w=behind.ActualWidth,h=behind.ActualHeight;
   behind.Clip=new RectangleGeometry(new Rect(0,0,w,h),25,25);
   texture.Viewbox=new Rect((pos.X+6)/win.ActualWidth,(pos.Y-6)/win.ActualHeight,(w-12)/win.ActualWidth,(h+12)/win.ActualHeight);
  };
  behind.SizeChanged+=(o,e)=>fit();win.SizeChanged+=(o,e)=>fit();El<ScrollViewer>("Body").ScrollChanged+=(o,e)=>fit();
  win.MouseMove+=(o,e)=>{if(!moving)return;var p=e.GetPosition(behind);if(behind.ActualWidth>0)glow.Center=glow.GradientOrigin=new Point(p.X/behind.ActualWidth,Math.Min(1,Math.Max(0,p.Y/behind.ActualHeight)));};
 }


 }

 static void Help(bool show){
  El<Border>("Help").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsEnabled=!show;
  if(show)Btn("Back").Focus();else Btn("Guide").Focus();
 }
 static void Wire(){
  LoadStudio();Landscape();SetupLook();
  Btn("Guide").Click+=(o,e)=>{Preferences(false);Appearance(false);Panel(false);GameList(false);Help(!El<Border>("Help").IsVisible);};
  Btn("Back").Click+=(o,e)=>Help(false);
  Btn("Min").Click+=(o,e)=>win.WindowState=WindowState.Minimized;
  Btn("Close").Click+=(o,e)=>win.Close();
  win.StateChanged+=(o,e)=>{if(win.WindowState==WindowState.Maximized)win.WindowState=WindowState.Normal;};
  win.KeyDown+=(o,e)=>{if(e.Key==System.Windows.Input.Key.Escape){Preferences(false);Appearance(false);Panel(false);GameList(false);Help(false);}};
  InitPing();MonitorInit();BindStudio();
 }

 [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h,int cmd);
 [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
 [STAThread] static void Main(string[] args){
#if !PREVIEW
  LoadOptions();
  if(args.Length==1&&args[0]=="--chatgpt"){ChatLaunch();return;}
  if(args.Length>0)return;
  bool first;var single=new System.Threading.Mutex(true,@"Local\FluxGameCommunity-User-"+System.Diagnostics.Process.GetCurrentProcess().SessionId,out first);
  if(!first){foreach(var p in Process.GetProcessesByName("FluxGameCommunity"))if(p.MainWindowHandle!=IntPtr.Zero){ShowWindow(p.MainWindowHandle,9);SetForegroundWindow(p.MainWindowHandle);break;}return;}
#endif
  var app=new Application();
  using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Main.xaml"))win=(Window)XamlReader.Load(stream);
  win.FontFamily=new FontFamily(new Uri("pack://application:,,,/"),"./fonts/#Inter, Segoe UI");
  Btn("StartZap").IsEnabled=Btn("StopZap").IsEnabled=false;
  Btn("StartZap").Click+=(o,e)=>ZapAction(false);
  Btn("StopZap").Click+=(o,e)=>ZapAction(true);
  Wire(); InitPrefs(); InitModes();
  InitHapp();
  BindPanel();
  Btn("Refresh").Click+=async(o,e)=>await Update();
  var timer=new DispatcherTimer{Interval=TimeSpan.FromSeconds(cfg.Refresh)};
  timer.Tick+=async(o,e)=>{timer.Interval=TimeSpan.FromSeconds(cfg.Refresh);if(win.WindowState!=WindowState.Minimized)await Update();};
  win.Loaded+=async(o,e)=>{
   StartPing();
   await Update();
#if PREVIEW

   if(!Btn("ConnectHapp").IsEnabled && Btn("ConnectHapp").Content.ToString().StartsWith("Проверяю"))throw new Exception("Startup failed"); Help(true);Help(false);
   Label("Route","Wi-Fi"); Label("Summary","Физический адаптер"); Label("Advice","Пинг до контрольного узла может отличаться от задержки в игре."); Label("Zap","Выберите профиль Zapret");Label("Socks","Happ · проверка локального прокси");Label("Stamp","Flux Game Community");
   await TestPing();win.UpdateLayout();
   if(ConnectLabel(false,false)!="Подключить Happ"||ConnectLabel(true,false)!="SOCKS5 активен")throw new Exception();
   Colorize(4);TestOptions();DemoTrend();SetConnect(false);Label("Game","");Btn("StopZap").Visibility=Visibility.Collapsed;Btn("StartZap").Visibility=Visibility.Visible;Btn("StartZap").IsEnabled=false;El<System.Windows.Shapes.Ellipse>("Signal").Fill=Ink(green);Label("ModeInfo","Обычный режим");if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="off"){SetAutomatic(false);Appearance(true);Tab("Monitor");}else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="compact"){ui.Compact=true;FillStudio();}else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="system"){Appearance(true);Tab("System");}else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="monitor"){Appearance(true);Tab("Monitor");}else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="yes"){Preferences(true);ListBoxVpn.IsDropDownOpen=true;win.UpdateLayout();ListBoxVpn.IsDropDownOpen=false;}else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="layout")Appearance(true);else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="help")Help(true);else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="apps")Panel(true);else if(Environment.GetEnvironmentVariable("LOOK_PANEL")=="games"){GameList(true);El<TextBox>("Names").Text="cs2\r\nDota2\r\nRustClient\r\nFortniteClient-Win64-Shipping";ListRules();RulesBox.SelectedIndex=2;El<CheckBox>("Override").IsChecked=true;El<StackPanel>("RuleBody").IsEnabled=true;El<CheckBox>("Rule3").IsChecked=true;}await Task.Delay(200);win.UpdateLayout();var img=new RenderTargetBitmap((int)win.ActualWidth,(int)win.ActualHeight,96,96,PixelFormats.Pbgra32);
   img.Render(win);var enc=new PngBitmapEncoder();enc.Frames.Add(BitmapFrame.Create(img));using(var f=File.Create("preview.png"))enc.Save(f);win.Close();
#else
   timer.Start();if(cfg.Kind==0&&cfg.AutoConnect)await ConnectHapp();
   if(!File.Exists(settingsFile))Preferences(true);
#endif
  };
  win.MaxHeight=SystemParameters.WorkArea.Height;
  app.Run(win);
#if !PREVIEW
  GC.KeepAlive(single);
#endif
 }
}
