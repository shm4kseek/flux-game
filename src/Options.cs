using System;
using System.IO;
using System.Net.Sockets;
using System.Diagnostics;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Web.Script.Serialization;
using System.Security.Cryptography;
using Microsoft.Win32;

partial class Bridge {
 static string gameDir {get{return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"FluxGameCommunity");}}
 static readonly string settingsFile=Path.Combine(gameDir,"settings.json");
 public class Options : Service {
  public string BrowserButton="Открыть",ChatButton="Открыть";
  public int BrowserActionId=0,ChatActionId=0;
  public Service[] Others=new Service[0];
  public string Profile="", Browser="", Chat="", Fingerprint="";
  public int PingEvery=15;
  public int Refresh=8, Delay=15, Poll=2, Samples=3, Timeout=750;
  public bool AutoMode=false, Elevated=true, RequireFilter=true, OpenChat=false, LaunchBrowser=false;
 }
 static Options cfg=new Options();
 static string folder {get{return String.IsNullOrWhiteSpace(cfg.Profile)?"":Path.GetDirectoryName(cfg.Profile)??"";}}
 static string clientPath {get{return cfg.Happ;}}
 static readonly JavaScriptSerializer json=new JavaScriptSerializer();
 static string[] files={"Happ","Profile","Browser","Chat"};
 static string[] flags={"AutoOpen","AutoConnect","AutoMode","Elevated","RequireFilter","UseHttp","OpenChat","LaunchBrowser"};
 static string[] numbers={"SocksPort","HttpPort","Wait","Refresh","Delay","Poll","Samples","Timeout","PingEvery"};
 static int[] low={1,1,2,2,0,1,1,100,5}, high={65535,65535,120,120,180,30,10,5000,300};
 static void Validate(Options o){
  ValidateServices(o);
  if(o.BrowserActionId<0||o.BrowserActionId>1||o.ChatActionId<0||o.ChatActionId>2)throw new Exception("Проверьте действия кнопок.");
  for(int i=0;i<numbers.Length;i++){
   int v=(int)typeof(Options).GetField(numbers[i]).GetValue(o);
   if(v<low[i]||v>high[i])throw new Exception(numbers[i]+" — допустимый диапазон "+low[i]+"–"+high[i]);
  }
  foreach(var name in files){
   var p=(string)typeof(Options).GetField(name).GetValue(o);
   if(String.IsNullOrEmpty(p))continue;
   string ext=Path.GetExtension(p).ToLowerInvariant();
   if(p.IndexOfAny(Path.GetInvalidPathChars())>=0||!System.Text.RegularExpressions.Regex.IsMatch(p,@"^[A-Za-z]:[\\/]")||
     !(name=="Profile"?(ext==".bat"||ext==".cmd"):ext==".exe"))throw new Exception("Проверьте путь "+name);
  }
 }
 static string Find(params string[] paths){return paths.Select(Environment.ExpandEnvironmentVariables).FirstOrDefault(File.Exists)??"";}
 static Options Defaults(){
  return new Options{
   Happ=Find(@"%ProgramFiles%\FlyFrogLLC\Happ\Happ.exe"),
   Browser=Find(@"%ProgramFiles%\Google\Chrome\Application\chrome.exe",@"%LocalAppData%\Google\Chrome\Application\chrome.exe",@"%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe"),
   Chat=Find(@"%LocalAppData%\Microsoft\WindowsApps\chatgpt-desktop.exe")
  };
 }
 static void LoadOptions(){
  cfg=Defaults();
  if(!File.Exists(settingsFile))return;
  try{
   var saved=json.Deserialize<Options>(File.ReadAllText(settingsFile));
   if(saved.Kind==0&&saved.Happ!=""&&!IsHapp(saved.Happ)){saved.Kind=1;saved.Name="Мой VPN";saved.AutoConnect=false;}
   Validate(saved);cfg=saved;
  }catch{MessageBox.Show("Не удалось прочитать настройки. Проверьте раздел «Подключения».","Flux Game");}
 }
 static void Fill(Options o){
  foreach(string key in files.Concat(numbers))El<TextBox>("Opt"+key).Text=Convert.ToString(typeof(Options).GetField(key).GetValue(o));
  foreach(string key in flags)El<CheckBox>("Opt"+key).IsChecked=(bool)typeof(Options).GetField(key).GetValue(o);
 }
 static void Preferences(bool show){
  if(show){Panel(false);GameList(false);Help(false);Appearance(false);Fill(cfg);BeginProfiles();}
  El<Border>("Prefs").Visibility=show?Visibility.Visible:Visibility.Collapsed;
  El<ScrollViewer>("Body").IsEnabled=!show;
  if(show){El<ScrollViewer>("PrefsScroll").ScrollToTop();Btn("SavePrefs").Focus();}
 }
 static void SaveOptions(){
  try{
   if(connecting||chatBusy)throw new Exception("Дождитесь окончания подключения.");
   var o=json.Deserialize<Options>(json.Serialize(cfg));o.Fingerprint="";
   foreach(string key in files)typeof(Options).GetField(key).SetValue(o,El<TextBox>("Opt"+key).Text.Trim().Trim('"'));
   foreach(string key in numbers.Skip(3)){
    int v;if(!int.TryParse(El<TextBox>("Opt"+key).Text,out v))throw new Exception("Введите целое число в поле "+key);
    typeof(Options).GetField(key).SetValue(o,v);
   }
   foreach(string key in flags)typeof(Options).GetField(key).SetValue(o,El<CheckBox>("Opt"+key).IsChecked==true);
   SaveProfiles(o);Validate(o);
   foreach(string key in files){
    var p=(string)typeof(Options).GetField(key).GetValue(o);
    if(p!=""&&!File.Exists(p))throw new Exception("Файл не найден — "+p);
   }
   if(o.Profile.Length>0){
    o.Fingerprint=Fingerprint(o.Profile);
    if((cfg.Fingerprint!=o.Fingerprint||o.Profile!=cfg.Profile||o.Elevated&&!cfg.Elevated)&&
      MessageBox.Show(win,"Разрешить запуск этого сценария? Выбирайте только доверенные файлы. Убедитесь, что доверяете также всем зависимостям.\n\n"+o.Profile+"\nSHA-256  "+o.Fingerprint,"Привязка Zapret",MessageBoxButton.YesNo,MessageBoxImage.Warning,MessageBoxResult.No)!=MessageBoxResult.Yes)return;
   }
   Directory.CreateDirectory(gameDir);
   File.WriteAllText(settingsFile,json.Serialize(o));
   cfg=o;PingInterval();ApplyService();Preferences(false);Label("Stamp","Настройки сохранены");
  }catch(Exception e){Error(e);}
 }
 static void InitPrefs(){
  BindProfiles();
  Btn("PrefsButton").Click+=(o,e)=>Preferences(!El<Border>("Prefs").IsVisible);
  Btn("SavePrefs").Click+=async(o,e)=>{SaveOptions();await Update();};
  Btn("CancelPrefs").Click+=(o,e)=>Preferences(false);
  Btn("DetectApps").Click+=(o,e)=>{
   var d=Defaults();foreach(var k in files){
    var val=(string)typeof(Options).GetField(k).GetValue(d);
    if(val.Length>0&&El<TextBox>("Opt"+k).Text.Length==0&&(k!="Happ"||KindBox.SelectedIndex==0))El<TextBox>("Opt"+k).Text=val;
   }
  };
  foreach(string key in files){
   string k=key;
   Btn("Pick"+k).Click+=(o,e)=>{
    var dlg=new OpenFileDialog{CheckFileExists=true,Filter=k=="Profile"?"Zapret (*.bat, *.cmd)|*.bat;*.cmd":"Приложение (*.exe)|*.exe"};
    if(dlg.ShowDialog(win)==true){
     El<TextBox>("Opt"+k).Text=dlg.FileName;
     if(k=="Happ"&&KindBox.SelectedIndex==0&&!IsHapp(dlg.FileName)){
      KindBox.SelectedIndex=1;El<TextBox>("VpnName").Text=Path.GetFileNameWithoutExtension(dlg.FileName);
     }
    }
   };
  }
  Btn("Flowseal").Click+=(o,e)=>Process.Start("https://github.com/Flowseal/zapret-discord-youtube");
  Btn("Bolvan").Click+=(o,e)=>Process.Start("https://github.com/bol-van/zapret2");
 }
 static string Fingerprint(string p){
  using(var a=SHA256.Create())using(var f=File.OpenRead(p))return BitConverter.ToString(a.ComputeHash(f)).Replace("-","");
 }
 static bool Verified(){try{return File.Exists(cfg.Profile)&&cfg.Fingerprint==Fingerprint(cfg.Profile);}catch{return false;}}
 static bool Running(string name){
  var all=Process.GetProcessesByName(name);foreach(var p in all)p.Dispose();return all.Length>0;
 }
 static bool Active(){return Running("winws")||Running("winws2");}
 static bool Socks(){
  using(var c=new TcpClient())try{
   var a=c.BeginConnect("127.0.0.1",cfg.SocksPort,null,null);
   using(var wait=a.AsyncWaitHandle)if(!wait.WaitOne(900))return false;
   c.EndConnect(a);var stream=c.GetStream();stream.ReadTimeout=900;stream.WriteTimeout=900;
   stream.Write(new byte[]{5,1,0},0,3);return stream.ReadByte()==5&&stream.ReadByte()==0;
  }catch{return false;}
 }
 static void StartZapret(){
  if(!Verified())throw new Exception("Выберите или повторно подтвердите профиль в «Подключениях».");
  if(Active())return;
  if(cfg.RequireFilter&&!FilterOff())throw new Exception("Отключите Game Filter в своей сборке или проверьте настройки.");
  Process.Start(new ProcessStartInfo(cfg.Profile){WorkingDirectory=folder,UseShellExecute=true,Verb=cfg.Elevated?"runas":"open"});
 }
}
