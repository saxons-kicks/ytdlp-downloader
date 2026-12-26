import { describe, expect, it } from "vitest";
import { DICTIONARIES, presetName, t, themeDisplayName, type I18nKey } from "./i18n";

describe("PulseDL i18n (EN / PT-BR)", () => {
  it("keeps 100% key parity and non-empty values between English and Portuguese", () => {
    const enKeys = Object.keys(DICTIONARIES.en).sort();
    const ptKeys = Object.keys(DICTIONARIES["pt-BR"]).sort();
    expect(enKeys).toEqual(ptKeys);

    for (const key of enKeys as I18nKey[]) {
      expect(DICTIONARIES.en[key].trim().length).toBeGreaterThan(0);
      expect(DICTIONARIES["pt-BR"][key].trim().length).toBeGreaterThan(0);
    }
  });

  it("interpolates template parameters in both languages", () => {
    expect(t("en", "toast.batchAdded", { count: 4 })).toBe("4 download(s) added to queue!");
    expect(t("pt-BR", "toast.batchAdded", { count: 4 })).toBe("4 download(s) adicionados a fila!");
    expect(presetName("en", "whatsapp", "fallback")).toBe("WhatsApp / Mobile");
    expect(presetName("pt-BR", "whatsapp", "fallback")).toBe("WhatsApp / Celular");
    expect(themeDisplayName("en", "midnight")).toBe("Midnight");
    expect(themeDisplayName("pt-BR", "midnight")).toBe("Meia-Noite");
  });
});
