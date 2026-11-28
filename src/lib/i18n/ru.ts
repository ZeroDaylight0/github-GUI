export const ru = {
  app: {
    name: "Grafit",
  },
  window: {
    minimize: "Свернуть",
    maximize: "Развернуть",
    restore: "Восстановить",
    close: "Закрыть",
  },
  mode: {
    label: "Режим",
    simple: "Простой",
    advanced: "Продвинутый",
  },
  theme: {
    dark: "Тёмная тема",
    light: "Светлая тема",
    system: "Как в системе",
  },
  tray: {
    show: "Показать Grafit",
    quit: "Выйти",
  },
  common: {
    search: "Команды и поиск",
    account: "Аккаунт",
  },
  welcome: {
    greetingMorning: "Доброе утро",
    greetingDay: "Добрый день",
    greetingEvening: "Добрый вечер",
    greetingNight: "Доброй ночи",
    subtitle: "С чего начнём?",
    dropTitle: "Перетащите папку проекта сюда",
    dropHint: "Если в ней ещё нет Git, предложим инициализировать и создать репозиторий",
    chooseFolder: "Выбрать папку",
    newRepo: "Новый репозиторий",
    newRepoHint: "Имя, видимость, лицензия, README и .gitignore на одном экране",
    create: "Создать",
    clone: "Клонировать",
    cloneUrl: "Ссылка на репозиторий",
    recent: "Недавние проекты",
    noRecent: "Здесь появятся открытые проекты",
  },
} as const;

type Widen<T> = { [K in keyof T]: T[K] extends string ? string : Widen<T[K]> };
export type Dictionary = Widen<typeof ru>;
