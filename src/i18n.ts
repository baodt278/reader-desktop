// The language of the interface. Every text is written in both, side by side: tr(English, Vietnamese).

export type Lang = "en" | "vi";
let current: Lang = "en";

export const setLang = (lang: Lang) => {
  current = lang;
  document.documentElement.lang = lang;
};
export const getLang = () => current;

/** The language of the system, for the very first start. */
export const systemLang = (): Lang => (navigator.language?.toLowerCase().startsWith("vi") ? "vi" : "en");

/** The text in the chosen language. {name} in it is filled in from vars: the order of words differs between languages. */
export function tr(en: string, vi: string, vars?: Record<string, string | number>): string {
  const text = current === "vi" ? vi : en;
  return vars ? text.replace(/\{(\w+)\}/g, (_, name: string) => String(vars[name] ?? "")) : text;
}
