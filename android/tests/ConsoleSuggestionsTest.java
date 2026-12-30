package org.nvrs.android;

import java.util.List;

/** Host checks for console completion without Android, an IME or game files. */
public final class ConsoleSuggestionsTest {
    public static void main(String[] args) {
        ConsoleSuggestions model = new ConsoleSuggestions("ToggleGodMode\ntgm\nTGM\ncoc\nPlaySound\n"
                + ".AddItem\n.EquipItem\n.AddPerk\n.SetActorValue\n.SetAV\n.GetMod_Value\n");
        check(model.suggest("", 0, 99).get(0).label.equals("player."));
        List<ConsoleSuggestions.Suggestion> first = model.suggest("pla", 3, 99);
        check(first.size() == 2 && first.get(0).line.equals("player.") && first.get(0).cursor == 7);
        check(first.get(1).line.equals("PlaySound"));
        check(model.suggest("tg", 2, 99).size() == 1);
        check(model.suggest("tg", 2, 99).get(0).line.equals("tgm"));
        List<ConsoleSuggestions.Suggestion> player = model.suggest("player.", 7, 99);
        check(player.get(0).label.equals("AddItem") && player.get(0).line.equals("player.AddItem"));
        check(player.get(1).line.equals("player.EquipItem"));
        check(model.suggest("player.co", 9, 99).isEmpty());
        check(model.suggest("PLAYER.getm", 11, 99).get(0).line.equals("PLAYER.GetMod_Value"));
        check(model.suggest("player.add", 10, 99).size() == 2);
        check(model.suggest("player.ad", 9, 12).isEmpty());
        check(model.suggest("coc pla", 7, 99).isEmpty());
        String comma = "player.add,0000000f,100";
        ConsoleSuggestions.Suggestion item = model.suggest(comma, 10, 99).get(0);
        check(item.line.equals("player.AddItem,0000000f,100"));
        check(item.cursor == "player.AddItem".length());
        check(model.suggest(comma, 11, 99).isEmpty());
        check(model.suggest("co\tplace", 2, 99).get(0).line.equals("coc\tplace"));
        check(model.suggest("player.AddItem 0", 16, 99).isEmpty());
        String editing = "  player.aDDwrong 0000000f 10";
        ConsoleSuggestions.Suggestion completion = model.suggest(editing, 12, 99).get(0);
        check(completion.line.equals("  player.AddItem 0000000f 10"));
        check(completion.cursor == "  player.AddItem".length());
        check(!model.hasHistory());
        model.remember(completion.line);
        check(model.hasHistory());
        model.remember("tgm");
        model.remember(completion.line);
        List<ConsoleSuggestions.Suggestion> recent = model.suggest("", 0, 99);
        check(recent.size() == 2 && recent.get(0).line.equals(completion.line));
        check(recent.get(0).cursor == completion.line.length());
        check(model.suggest("pla", 3, 99).get(0).line.equals("player."));
        for (int i = 0; i < 20; i++) model.remember("help " + i);
        recent = model.suggest("", 0, 99);
        check(recent.size() == 16 && recent.get(0).line.equals("help 19"));
        check(recent.get(15).line.equals("help 4"));
        System.out.println("Console suggestion checks passed");
    }

    private static void check(boolean ok) {
        if (!ok) throw new AssertionError();
    }
}
