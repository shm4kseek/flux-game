using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Sockets;
using System.Windows;
using System.Windows.Controls;

partial class Bridge {
 public class Service {
  public string Name="Happ", Happ="";
  public int Kind=0, SocksPort=10808, HttpPort=10809, Wait=20;
  public bool UseHttp, AutoOpen, AutoConnect;
 }
 static bool IsHapp(string path){
  return String.Equals(Path.GetFileName(path),"Happ.exe",StringComparison.OrdinalIgnoreCase);
 }
 static void ValidateServices(Options o){
  var names=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
  foreach(var p in new Service[]{o}.Concat(o.Others)){
   if(String.IsNullOrWhiteSpace(p.Name)||p.Name.Length>24||p.Name.Any(Char.IsControl)||!names.Add(p.Name))
    throw new Exception("Задайте каждому профилю уникальное название до 24 символов.");
   if(p.Kind<0||p.Kind>2||p.HttpPort<1||p.HttpPort>65535||p.SocksPort<1||p.SocksPort>65535||p.Wait<2||p.Wait>120)
    throw new Exception(p.Name+" — порты от 1 до 65535, ожидание от 2 до 120 с.");
   if(p.Happ!=""&&!System.Text.RegularExpressions.Regex.IsMatch(p.Happ,@"^[A-Za-z]:[\\/].+\.exe$",System.Text.RegularExpressions.RegexOptions.IgnoreCase))
    throw new Exception(p.Name+" — выберите локальный .exe.");
   if(p.Kind==0&&p.Happ!=""&&!IsHapp(p.Happ))throw new Exception("Для другого клиента выберите свой прокси или только запуск.");
   if(p.Happ==""&&(p.Kind==2||p.AutoOpen||p.AutoConnect))throw new Exception(p.Name+" — укажите файл для запуска.");
  }
 }
 static List<Service> drafts;
 static int selected;
 static bool changing;
 static ComboBox KindBox {get{return El<ComboBox>("VpnKind");}}
 static ComboBox ListBoxVpn {get{return El<ComboBox>("VpnList");}}
 static void BeginProfiles(){
  var first=new Service();
  CopyService(cfg,first);
  drafts=new List<Service>{first};drafts.AddRange(cfg.Others);
  SelectDraft(0);
 }
 static void CopyService(Service from,Service to){
  foreach(var f in typeof(Service).GetFields())f.SetValue(to,f.GetValue(from));
 }
 static void SelectDraft(int index){
  changing=true;selected=index;
  var p=drafts[index];
  ListBoxVpn.ItemsSource=drafts.Select(d=>d.Name).ToArray();
  ListBoxVpn.SelectedIndex=index;
  El<TextBox>("VpnName").Text=p.Name;
  El<TextBox>("OptHapp").Text=p.Happ;
  foreach(var key in new[]{"HttpPort","SocksPort","Wait"})
   El<TextBox>("Opt"+key).Text=typeof(Service).GetField(key).GetValue(p).ToString();
  KindBox.SelectedIndex=p.Kind;
  El<CheckBox>("OptUseHttp").IsChecked=p.UseHttp;
  El<CheckBox>("OptAutoOpen").IsChecked=p.AutoOpen;
  El<CheckBox>("OptAutoConnect").IsChecked=p.AutoConnect;
  Btn("DeleteVpn").IsEnabled=drafts.Count>1;
  KindChanged();changing=false;
 }
 static void KindChanged(){
  int k=KindBox.SelectedIndex;
  Visible("VpnPorts",k!=2);Visible("OptUseHttp",k!=2);Visible("OptAutoConnect",k==0);
  Label("VpnHint",k==0?"Сервер выбирается в Happ. Для приложения ChatGPT укажите HTTP-порт.":
   k==1?"Подключитесь в клиенте. Для уже работающего прокси на 127.0.0.1 файл можно не указывать. ChatGPT требует HTTP.":
   "Flux открывает программу без команд. Подключение и маршруты контролирует сам VPN. Туннель может влиять на игры.");
 }
 static void ReadDraft(){
  var p=new Service{Name=El<TextBox>("VpnName").Text.Trim(),Kind=KindBox.SelectedIndex,
   Happ=El<TextBox>("OptHapp").Text.Trim().Trim('"'),AutoOpen=El<CheckBox>("OptAutoOpen").IsChecked==true,
   UseHttp=El<CheckBox>("OptUseHttp").IsChecked==true};
  p.AutoConnect=p.Kind==0&&El<CheckBox>("OptAutoConnect").IsChecked==true;
  if(p.Kind!=2&&(!Int32.TryParse(El<TextBox>("OptSocksPort").Text,out p.SocksPort)||
    !Int32.TryParse(El<TextBox>("OptHttpPort").Text,out p.HttpPort)||!Int32.TryParse(El<TextBox>("OptWait").Text,out p.Wait)))
   throw new Exception("Проверьте порты и время ожидания.");
  var check=new Options();CopyService(p,check);ValidateServices(check);
  drafts[selected]=p;
 }
 static void SaveProfiles(Options o){
  ReadDraft();CopyService(drafts[selected],o);
  o.Others=drafts.Where((p,i)=>i!=selected).ToArray();
 }
 static void BindProfiles(){
  KindBox.SelectionChanged+=(o,e)=>KindChanged();
  ListBoxVpn.SelectionChanged+=(o,e)=>{
   if(changing||ListBoxVpn.SelectedIndex<0)return;
   try{ReadDraft();SelectDraft(ListBoxVpn.SelectedIndex);}
   catch(Exception ex){changing=true;ListBoxVpn.SelectedIndex=selected;changing=false;Error(ex);}
  };
  Btn("NewVpn").Click+=(o,e)=>{
   try{ReadDraft();int n=1;while(drafts.Any(d=>d.Name=="VPN "+n))n++;drafts.Add(new Service{Name="VPN "+n,Kind=1});SelectDraft(drafts.Count-1);}
   catch(Exception ex){Error(ex);}
  };
  Btn("DeleteVpn").Click+=(o,e)=>{
   if(drafts.Count<=1)return;
   drafts.RemoveAt(selected);SelectDraft(0);
  };
 }
 static string Protocol {get{return cfg.UseHttp?"HTTP":"SOCKS5";}}
 static bool HttpReady(){
  using(var c=new TcpClient())try{
   var a=c.BeginConnect("127.0.0.1",cfg.HttpPort,null,null);
   using(var wait=a.AsyncWaitHandle)if(!wait.WaitOne(900))return false;
   c.EndConnect(a);return true;
  }catch{return false;}
 }
 static bool Ready(bool chat=false){return cfg.Kind!=2&&((chat||cfg.UseHttp)?HttpReady():Socks());}
 static void ApplyService(){
  bool proxy=cfg.Kind!=2;
  Label("ClientTitle","Открыть "+cfg.Name);
  Label("Socks",cfg.Name+" · "+(proxy?Protocol:"только запуск"));
  Visible("OpenHapp",cfg.Happ!="");Visible("ConnectHapp",proxy);
  foreach(string key in new[]{"Pin","WebChat","DesktopChat"})Btn(key).IsEnabled=proxy;
  Label("QuickLabel","ChatGPT через прокси");
  LayoutTiles(LayoutMask());SetConnect(false);
 }
}
