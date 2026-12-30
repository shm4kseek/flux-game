using System;
using System.IO;
using System.Web.Script.Serialization;
partial class Bridge {
 static void TestOptions(){
  var sample=new Options{Delay=45,HttpPort=8888,AutoOpen=true};
  Validate(sample);
  var back=json.Deserialize<Options>(json.Serialize(sample));
  if(back.Delay!=45||back.HttpPort!=8888||!back.AutoOpen)throw new Exception("round trip");
  foreach(int port in new[]{-1,0,65536}){
   sample.HttpPort=port;bool rejected=false;
   try{Validate(sample);}catch{rejected=true;}
   if(!rejected)throw new Exception("port validation");
  }
  var empty=new Options();
  Validate(empty);
  empty.Profile="wrong.exe";
  bool invalid=false;try{Validate(empty);}catch{invalid=true;}
  if(!invalid)throw new Exception("profile validation");
  SetLook(2,56,85,false,17,60,false);
  if(El<System.Windows.Controls.Image>("Tide").Opacity!=.6)throw new Exception("appearance");
  SetLook(4,34,60,true);
  Preferences(true);Preferences(false);Panel(true);Panel(false);Colorize(3);Colorize(4);
  Console.WriteLine("OK: modes, settings, validation, panels, themes");
 }
}
