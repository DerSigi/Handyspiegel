#!/usr/bin/env python3
"""Erzeugt die beiden iPhone-Kurzbefehle (unsigniert). Signiert werden sie auf macOS mit `shortcuts sign`."""
import plistlib, sys, uuid
NS = uuid.UUID("6b1d2f0e-6d6c-4f0f-9d8e-7a5f3c1b2a90")
def uid(n): return str(uuid.uuid5(NS, n)).upper()
OBJ = "\ufffc"

def out(name, label): return {"OutputUUID": uid(name), "OutputName": label, "Type": "ActionOutput"}
ITEM = {"Type": "Variable", "VariableName": "Repeat Item"}
INPUT = {"Type": "ExtensionInput"}
def attach(v): return {"Value": v, "WFSerializationType": "WFTextTokenAttachment"}
def text(*parts):
    s, at = "", {}
    for p in parts:
        if isinstance(p, str): s += p
        else: at["{%d, 1}" % len(s)] = p; s += OBJ
    return {"Value": {"string": s, "attachmentsByRange": at}, "WFSerializationType": "WFTextTokenString"}
def fields(d): return {"Value": {"WFDictionaryFieldValueItems": [{"WFItemType": 0, "WFKey": text(k), "WFValue": text(v)} for k, v in d.items()]},
                       "WFSerializationType": "WFDictionaryFieldValue"}
def act(kind, name=None, **p):
    if name: p["UUID"] = uid(name)
    return {"WFWorkflowActionIdentifier": "is.workflow.actions." + kind, "WFWorkflowActionParameters": p}
def each(group, inp): return act("repeat.each", GroupingIdentifier=uid(group), WFControlFlowMode=0, WFInput=attach(inp))
def each_end(group, name): return act("repeat.each", name, GroupingIdentifier=uid(group), WFControlFlowMode=2)
def when(group, v, cond, s=None):
    p = dict(GroupingIdentifier=uid(group), WFControlFlowMode=0, WFCondition=cond, WFInput={"Type": "Variable", "Variable": attach(v)})
    if s is not None: p["WFConditionalActionString"] = s
    return act("conditional", **p)
def otherwise(group): return act("conditional", GroupingIdentifier=uid(group), WFControlFlowMode=1)
def end(group, name): return act("conditional", name, GroupingIdentifier=uid(group), WFControlFlowMode=2)
CONTAINS, HAS_VALUE = 99, 100
ADR = out("adresse", "Text")

def workflow(actions, color, glyph, types, classes, clipboard_fallback):
    w = {"WFWorkflowMinimumClientVersionString": "900", "WFWorkflowMinimumClientVersion": 900, "WFWorkflowClientVersion": "2605.0.5",
         "WFWorkflowIcon": {"WFWorkflowIconStartColor": color, "WFWorkflowIconGlyphNumber": glyph}, "WFWorkflowTypes": types,
         "WFWorkflowOutputContentItemClasses": [], "WFWorkflowInputContentItemClasses": classes, "WFWorkflowActions": actions,
         "WFWorkflowHasOutputFallback": False, "WFWorkflowHasShortcutInputVariables": clipboard_fallback, "WFQuickActionSurfaces": [],
         "WFWorkflowImportQuestions": [{"ActionIndex": 0, "Category": "Parameter", "ParameterKey": "WFTextActionText", "DefaultValue": "",
                                        "Text": "Füge hier die kopierte Adresse deines PCs ein."}]}
    if clipboard_fallback: w["WFWorkflowNoInputBehavior"] = {"Name": "WFWorkflowNoInputBehaviorGetClipboard", "Parameters": {}}
    return w

adresse = act("gettext", "adresse", WFTextActionText="")
def post_text(n): return act("downloadurl", n, WFURL=text(ADR, "/text"), WFHTTPMethod="POST", ShowHeaders=False, WFHTTPBodyType="JSON", WFJSONValues=fields({"text": ITEM}))
an_pc = workflow([
    adresse,
    each("schleife", INPUT),
    act("getitemtype", "art", WFInput=attach(ITEM)),
    when("istText", out("art", "Type"), CONTAINS, "Text"),
    post_text("p1"),
    otherwise("istText"),
    when("istURL", out("art", "Type"), CONTAINS, "URL"),
    post_text("p2"),
    otherwise("istURL"),
    act("getitemname", "name", WFInput=attach(ITEM)),
    act("urlencode", "namecodiert", WFInput=text(out("name", "Name")), WFEncodeMode="Encode"),
    act("properties.files", "endung", WFInput=attach(ITEM), WFContentItemPropertyName="File Extension"),
    act("downloadurl", "p3", WFURL=text(ADR, "/datei"), WFHTTPMethod="POST", ShowHeaders=True, WFHTTPBodyType="File", WFRequestVariable=attach(ITEM),
        WFHTTPHeaders=fields({"X-Name": out("namecodiert", "URL Encoded Text"), "X-Endung": out("endung", "File Extension")})),
    end("istURL", "eURL"),
    end("istText", "eText"),
    each_end("schleife", "antworten"),
    act("notification", WFNotificationActionTitle="Handyspiegel", WFNotificationActionBody=text(out("antworten", "Repeat Results")), WFNotificationActionSound=False),
], 4251333119, 59771, ["ActionExtension"], ["WFURLContentItem", "WFStringContentItem", "WFRichTextContentItem", "WFImageContentItem", "WFAVAssetContentItem",
    "WFPDFContentItem", "WFGenericFileContentItem", "WFFolderContentItem"][:7], True)

def value(n, key): return act("getvalueforkey", n, WFDictionaryKey=key, WFGetDictionaryValueType="Value", WFInput=attach(out("antwort", "Contents of URL")))
vom_pc = workflow([
    adresse,
    act("downloadurl", "antwort", WFURL=text(ADR, "/holen"), WFHTTPMethod="GET", ShowHeaders=False),
    value("text", "text"),
    when("hatText", out("text", "Dictionary Value"), HAS_VALUE),
    act("setclipboard", WFInput=attach(out("text", "Dictionary Value"))),
    end("hatText", "eT"),
    value("dateien", "dateien"),
    when("hatDateien", out("dateien", "Dictionary Value"), HAS_VALUE),
    each("laden", out("dateien", "Dictionary Value")),
    act("downloadurl", "geladen", WFURL=text(ITEM), WFHTTPMethod="GET", ShowHeaders=False),
    each_end("laden", "alle"),
    act("setclipboard", WFInput=attach(out("alle", "Repeat Results"))),
    value("teilen", "teilen"),
    when("sollTeilen", out("teilen", "Dictionary Value"), HAS_VALUE),
    act("share", WFInput=attach(out("alle", "Repeat Results"))),
    end("sollTeilen", "eS"),
    end("hatDateien", "eD"),
    value("hinweis", "hinweis"),
    act("notification", WFNotificationActionTitle="Handyspiegel", WFNotificationActionBody=text(out("hinweis", "Dictionary Value")), WFNotificationActionSound=False),
], 463140863, 59770, [], [], False)

for name, w in (("An PC", an_pc), ("Vom PC", vom_pc)):
    with open(f"{sys.argv[1] if len(sys.argv) > 1 else '.'}/{name}.unsigniert.shortcut", "wb") as f: plistlib.dump(w, f, fmt=plistlib.FMT_BINARY)
