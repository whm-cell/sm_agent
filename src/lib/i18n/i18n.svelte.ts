import type { AppLocale } from '$lib/types/ipc';
import { enUS, type MessageKey, zhCN } from '$lib/i18n/messages';

const catalogs = {
  'zh-CN': zhCN,
  'en-US': enUS
} as const;

const defaultLocale: AppLocale = 'zh-CN';
export const supportedLocales: AppLocale[] = ['zh-CN', 'en-US'];

export const localeState = $state<{ locale: AppLocale }>({
  locale: defaultLocale
});

export function setLocale(locale: AppLocale): void {
  const nextLocale = supportedLocales.includes(locale) ? locale : defaultLocale;
  localeState.locale = nextLocale;

  if (typeof document !== 'undefined') {
    document.documentElement.lang = nextLocale;
  }
}

export function t(key: MessageKey): string {
  const catalog = catalogs[localeState.locale] ?? catalogs[defaultLocale];
  return catalog[key] ?? catalogs['en-US'][key] ?? key;
}

export function formatMessage(key: MessageKey, values: Record<string, string | number>): string {
  return t(key).replace(/\{(\w+)\}/g, (match, name) => String(values[name] ?? match));
}

export function formatCount(count: number, key: MessageKey): string {
  return `${count} ${t(key)}`;
}
