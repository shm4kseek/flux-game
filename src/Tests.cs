using System;
using System.Linq;
using System.IO;
using System.Web.Script.Serialization;
partial class Bridge {
 static void TestOptions(){
  foreach(var weight in new[]{System.Windows.FontWeights.Normal,System.Windows.FontWeights.SemiBold,System.Windows.FontWeights.Bold}){
   var face=new System.Windows.Media.Typeface(win.FontFamily,System.Windows.FontStyles.Normal,weight,System.Windows.FontStretches.Normal);
   System.Windows.Media.GlyphTypeface glyph;
   if(!face.TryGetGlyphTypeface(out glyph)||!glyph.FontUri.ToString().Contains("/fonts/inter-")||!glyph.CharacterToGlyphMap.ContainsKey('Я'))throw new Exception("Embedded Inter "+weight);
  }
  Console.WriteLine("OK: embedded Inter with Cyrillic in three weights");
  Typography(false);Typography(true);
  System.Windows.Media.GlyphTypeface display;
  if(!new System.Windows.Media.Typeface(El<System.Windows.Controls.TextBlock>("Wordmark").FontFamily,System.Windows.FontStyles.Normal,System.Windows.FontWeights.Normal,System.Windows.FontStretches.Normal).TryGetGlyphTypeface(out display)||!display.FontUri.ToString().Contains("russoone")||!display.CharacterToGlyphMap.ContainsKey('Я'))throw new Exception("Russo One");
  Console.WriteLine("OK: embedded Russo One and display switch");
  var sample=new Options{Happ=@"C:\Demo\Happ.exe",Delay=45,HttpPort=8888,AutoOpen=true};
  Validate(sample);
  var back=json.Deserialize<Options>(json.Serialize(sample));
  if(back.Delay!=45||back.HttpPort!=8888||!back.AutoOpen)throw new Exception("round trip");
  foreach(int port in new[]{-1,0,65536}){
   sample.HttpPort=port;bool rejected=false;
   try{Validate(sample);}catch{rejected=true;}
   if(!rejected)throw new Exception("port validation");
  }
  var legacy=json.Deserialize<Options>("{\"HttpPort\":8118,\"UseHttp\":true}");
  Validate(legacy);
  if(legacy.Kind!=0||legacy.Name!="Happ"||legacy.HttpPort!=8118)throw new Exception("legacy settings");
  var empty=new Options();
  Validate(empty);
  empty.Profile="wrong.exe";
  bool invalid=false;try{Validate(empty);}catch{invalid=true;}
  if(!invalid)throw new Exception("profile validation");
  SetLook(2,56,85,false,17,60,false);
  if(El<System.Windows.Controls.Image>("Tide").Opacity!=.6)throw new Exception("appearance");
  SetLook(4,34,60,true);
  Preferences(true);Preferences(false);Panel(true);Panel(false);Colorize(3);Colorize(4);
  Preferences(true);
  Btn("NewVpn").RaiseEvent(new System.Windows.RoutedEventArgs(System.Windows.Controls.Button.ClickEvent));
  El<System.Windows.Controls.TextBox>("VpnName").Text="Home";
  El<System.Windows.Controls.CheckBox>("OptUseHttp").IsChecked=true;
  El<System.Windows.Controls.TextBox>("OptHttpPort").Text="8181";
  var saved=new Options();SaveProfiles(saved);Validate(saved);
  var copy=json.Deserialize<Options>(json.Serialize(saved));Validate(copy);
  if(copy.Name!="Home"||copy.HttpPort!=8181||!copy.UseHttp||copy.Kind!=1||copy.Others.Single().Name!="Happ")throw new Exception("profiles");
  ListBoxVpn.SelectedIndex=0;
  if(KindBox.SelectedIndex!=0)throw new Exception("switch");
  Preferences(false);
  var previous=cfg;cfg=copy;ApplyService();
  if(ConnectLabel(true,false)!="HTTP-порт открыт")throw new Exception("HTTP status");
  cfg.Kind=2;ApplyService();
  if(Ready()||Btn("Pin").IsEnabled)throw new Exception("client only");
  LayoutTiles(36);if(LayoutMask()!=36||El<System.Windows.Controls.Border>("Services").Visibility!=System.Windows.Visibility.Collapsed)throw new Exception("layout");
  cfg=previous;LayoutTiles(31);ApplyService();
  Console.WriteLine("OK: VPN profiles, HTTP, launch only, dashboard");
  Console.WriteLine("OK: modes, settings, validation, panels, themes");
 }
}
