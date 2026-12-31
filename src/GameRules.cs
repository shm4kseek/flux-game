using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows.Controls;

partial class Bridge {
 public class Rule {
  public bool Zap, Browser, Chat, Widget;
  public int Seconds=15;
 }
 static Rule activeRule;
 static string ruleGame="",editing="";
 static Dictionary<string,Rule> rules=new Dictionary<string,Rule>(StringComparer.OrdinalIgnoreCase),working;
 static string ruleFile=Path.Combine(gameDir,"games.json");
 static ComboBox RulesBox {get{return El<ComboBox>("RuleList");}}
 static void InitRules(){
#if !PREVIEW
  try{
   var saved=json.Deserialize<Dictionary<string,Rule>>(File.ReadAllText(ruleFile));
   foreach(var p in saved)if(p.Value!=null&&p.Value.Seconds>=5&&p.Value.Seconds<=300)rules[p.Key]=p.Value;
  }catch{}
#endif
  RulesBox.SelectionChanged+=(a,b)=>{if(working!=null&&RulesBox.SelectedItem!=null){SaveEditor();EditRule((string)RulesBox.SelectedItem);}};
  El<TextBox>("Names").LostKeyboardFocus+=(a,b)=>{if(working!=null)ListRules();};
  El<CheckBox>("Override").Click+=(a,b)=>El<StackPanel>("RuleBody").IsEnabled=El<CheckBox>("Override").IsChecked==true;
  El<Slider>("RuleRate").ValueChanged+=(a,b)=>Label("RuleRateValue",El<Slider>("RuleRate").Value.ToString());
 }
 static void ListRules(){
  SaveEditor();
  var names=GameNames().Distinct(StringComparer.OrdinalIgnoreCase).ToArray();
  var current=editing;editing="";RulesBox.ItemsSource=names;
  RulesBox.SelectedIndex=names.Length==0?-1:Math.Max(0,Array.IndexOf(names,current));
  El<CheckBox>("Override").IsEnabled=names.Length>0;
 }
 static void SaveEditor(){
  if(working==null||editing.Length==0)return;
  if(El<CheckBox>("Override").IsChecked!=true){working.Remove(editing);return;}
  working[editing]=new Rule{Zap=El<CheckBox>("Rule0").IsChecked==true,Browser=El<CheckBox>("Rule1").IsChecked==true,Chat=El<CheckBox>("Rule2").IsChecked==true,Widget=El<CheckBox>("Rule3").IsChecked==true,Seconds=(int)El<Slider>("RuleRate").Value};
 }
 static void EditRule(string key){
  editing=key;Rule r;
  bool own=working.TryGetValue(key,out r);
  if(!own)r=new Rule{Zap=El<CheckBox>("AutoZap").IsChecked==true,Chat=cfg.OpenChat,Browser=cfg.LaunchBrowser,Widget=ui.GameWidget,Seconds=ui.TickRate};
  El<CheckBox>("Override").IsChecked=own;El<StackPanel>("RuleBody").IsEnabled=own;
  bool[] values={r.Zap,r.Browser,r.Chat,r.Widget};
  for(int i=0;i<4;i++)El<CheckBox>("Rule"+i).IsChecked=values[i];
  El<Slider>("RuleRate").Value=r.Seconds;Label("RuleRateValue",r.Seconds.ToString());
 }
 static void SaveRules(string[] names){
  SaveEditor();
  var kept=working.Where(p=>names.Contains(p.Key,StringComparer.OrdinalIgnoreCase)).ToDictionary(p=>p.Key,p=>p.Value,StringComparer.OrdinalIgnoreCase);
  File.WriteAllText(ruleFile,json.Serialize(kept));rules=kept;
 }
 static void BeginRules(){
  editing="";working=new Dictionary<string,Rule>(rules,StringComparer.OrdinalIgnoreCase);ListRules();
 }
}
