/**
 * RMRP-helper — Desktop Tactical Client
 * Formatted Titles: [Статья/Пункт] [Номер] — [Название]
 * Clean Structured Parts (No walls of text!)
 * Collapsible Defense Shield (Only on click!)
 * Dedicated RP-Binder (Where settings directly help!)
 * Separate Static, Rank, Role, Name
 */

(function () {
  'use strict';

  if (typeof RMRP_DATA === 'undefined' || !RMRP_DATA.articles) {
    console.error('RMRP_DATA is missing!');
    return;
  }

  // Organization Profiles & Chips
  const ORG_PROFILES = {
    gibdd: {
      name: 'ГИБДД / ДПС',
      badge: '🚓 ГИБДД / ДПС',
      icon: '🚓',
      isState: true,
      defaultRank: 'Лейтенант',
      defaultRole: 'Инспектор ОБ ДПС',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'КоАП РФ', q: 'КоАП РФ' },
        { label: 'ПДД', q: 'ПДД' },
        { label: 'ФЗ о полиции', q: 'ФЗ «О полиции»' },
        { label: 'ЗОТ', q: 'ЗОТ' },
        { label: 'Оружие (63)', q: '63' },
        { label: 'Убийство (37)', q: '37' },
        { label: 'Угон (49)', q: '49' },
        { label: 'Взятка (79)', q: '79' },
        { label: 'Неподчинение', q: 'Неподчинение' }
      ]
    },
    mvd: {
      name: 'МВД / ГУВД (Полиция)',
      badge: '👮 МВД / ГУВД',
      icon: '👮',
      isState: true,
      defaultRank: 'Капитан',
      defaultRole: 'Оперуполномоченный УГРО',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'КоАП РФ', q: 'КоАП РФ' },
        { label: 'ФЗ о полиции', q: 'ФЗ «О полиции»' },
        { label: 'ПК РФ', q: 'ПК РФ' },
        { label: 'ЗОТ', q: 'ЗОТ' },
        { label: 'Убийство (37)', q: '37' },
        { label: 'Оружие (63)', q: '63' },
        { label: 'Наркотики (64)', q: '64' },
        { label: 'Взятка (79)', q: '79' },
        { label: 'DM', q: 'DM' }
      ]
    },
    fsb: {
      name: 'ФСБ',
      badge: '🕵️ ФСБ',
      icon: '🕵️',
      isState: true,
      defaultRank: 'Майор ФСБ',
      defaultRole: 'Спецагент ЦСН',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'ФЗ о ФСБ', q: 'ФЗ «О Федеральной службе безопасности»' },
        { label: 'Гостайна', q: 'государственной тайне' },
        { label: 'ЗОТ', q: 'ЗОТ' },
        { label: 'Теракт (53)', q: '53' },
        { label: 'Госизмена (69)', q: '69' },
        { label: 'Взятка (79)', q: '79' },
        { label: 'Оружие (63)', q: '63' }
      ]
    },
    rosgvard: {
      name: 'Росгвардия (ВНГ)',
      badge: '🛡️ Росгвардия',
      icon: '🛡️',
      isState: true,
      defaultRank: 'Прапорщик',
      defaultRole: 'Боец ОМОН / СОБР',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'ФЗ о Росгвардии', q: 'ФЗ «О Росгвардии»' },
        { label: 'ЗОТ', q: 'ЗОТ' },
        { label: 'Оружие (63)', q: '63' },
        { label: 'Беспорядки (60)', q: '60' },
        { label: 'Нападение на тюрьму', q: 'тюрьмы' },
        { label: 'Поставки', q: 'поставок' }
      ]
    },
    fsin: {
      name: 'ФСИН',
      badge: '⛓️ ФСИН',
      icon: '⛓️',
      isState: true,
      defaultRank: 'Капитан внутренней службы',
      defaultRole: 'Инспектор режима и охраны',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: '66-ФЗ ФСИН', q: 'ФСИН' },
        { label: 'ЗОТ', q: 'ЗОТ' },
        { label: 'Побег (87)', q: '87' },
        { label: 'Нападение на тюрьму', q: 'тюрьмы' },
        { label: 'Оружие (63)', q: '63' }
      ]
    },
    prok: {
      name: 'Прокуратура / Суд / СК',
      badge: '⚖️ Прокуратура/Суд',
      icon: '⚖️',
      isState: true,
      defaultRank: 'Юрист 1 класса',
      defaultRole: 'Следователь СК РФ',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'УПК РФ', q: 'УПК РФ' },
        { label: 'ПК РФ', q: 'ПК РФ' },
        { label: 'ФЗ о прокуратуре', q: 'прокуратуре' },
        { label: 'Превышение (77)', q: '77' },
        { label: 'Халатность (80)', q: '80' },
        { label: 'Взятка (79)', q: '79' }
      ]
    },
    gov: {
      name: 'Правительство / Мэрия',
      badge: '🏛️ Правительство',
      icon: '🏛️',
      isState: true,
      defaultRank: 'Советник',
      defaultRole: 'Служащий Аппарата Правительства',
      chips: [
        { label: 'Конституция', q: 'Конституция' },
        { label: 'ФКЗ о Правительстве', q: 'Правительстве' },
        { label: 'ФЗ о Госслужбе', q: 'государственной службе' },
        { label: 'ЗОТ', q: 'ЗОТ' }
      ]
    },
    army: {
      name: 'Армия (ВС РФ, ВЧ №12132)',
      badge: '🎖️ Армия (ВЧ №12132)',
      icon: '🎖️',
      isState: true,
      defaultRank: 'Сержант',
      defaultRole: 'Командир отделения охраны РОиО',
      chips: [
        { label: '🎖️ Уставы ВЧ', q: 'ВЧ' },
        { label: 'Внутренний устав', q: 'Внутренний устав' },
        { label: 'Строевой устав', q: 'Строевой устав' },
        { label: 'Устав КПС (Караулы)', q: 'Устав КПС' },
        { label: 'КПП-1 и КПП-2', q: 'КПП' },
        { label: 'Пост Склад', q: 'Главный Склад' },
        { label: 'Применение оружия', q: 'оружия' },
        { label: 'Субординация', q: 'Субординация' },
        { label: 'Строевая стойка', q: 'Строевая стойка' },
        { label: 'ЗОТ (Воинская часть)', q: 'ЗОТ' },
        { label: 'УК РФ (Проникновение 62.3)', q: '62.3' },
        { label: 'Поставки вооружения', q: 'поставок' }
      ]
    },
    cgb: {
      name: 'ЦГБ (Больница / Медики)',
      badge: '🏥 ЦГБ',
      icon: '🏥',
      isState: true,
      defaultRank: 'Врач-хирург',
      defaultRole: 'Сотрудник скорой помощи',
      chips: [
        { label: '29-ФЗ Здравоохранение', q: 'охране здоровья' },
        { label: 'Правила ЦГБ (п. 5.13)', q: '5.13' },
        { label: 'PG медика (п. 4.8.2)', q: '4.8.2' },
        { label: 'DM', q: 'DM' },
        { label: 'ЗЗ', q: 'ЗЗ' }
      ]
    },
    codd: {
      name: 'ЦОДД',
      badge: '🚗 ЦОДД',
      icon: '🚗',
      isState: true,
      defaultRank: 'Старший инспектор',
      defaultRole: 'Патруль ЦОДД',
      chips: [
        { label: 'ПДД', q: 'ПДД' },
        { label: 'ФЗ об ОДД', q: 'организации дорожного' },
        { label: 'Правила ЦОДД (п. 5.14)', q: '5.14' }
      ]
    },
    advokat: {
      name: 'Адвокатура',
      badge: '💼 Адвокат',
      icon: '💼',
      isState: true,
      defaultRank: 'Адвокат Палаты',
      defaultRole: 'Защитник по уголовным делам',
      chips: [
        { label: '50-ФЗ Адвокатура', q: 'адвокатской деятельности' },
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'ПК РФ', q: 'ПК РФ' },
        { label: 'Залог (Ст. 33)', q: '33' },
        { label: 'Смягчающие (Ст. 27)', q: '27' },
        { label: 'Права задержанного', q: 'Миранда' }
      ]
    },
    crime: {
      name: 'ОПГ / Мафия / Картель',
      badge: '💀 Крайм / ОПГ',
      icon: '💀',
      isState: false,
      defaultRank: 'Авторитет',
      defaultRole: 'Член группировки',
      chips: [
        { label: 'Ограбления игроков', q: 'Ограбления игроков' },
        { label: 'Похищения игроков', q: 'Похищения игроков' },
        { label: 'Война за КрАЗ', q: 'КрАЗ' },
        { label: 'Налеты', q: 'налетов' },
        { label: 'Зеленые зоны (ЗЗ)', q: 'ЗЗ' },
        { label: 'Маски (п. 5.12)', q: '5.12' },
        { label: 'DM', q: 'DM' },
        { label: 'PG', q: 'PG' },
        { label: 'Слив склада', q: '4.20' }
      ]
    },
    family: {
      name: 'Крайм Семья',
      badge: '👥 Крайм Семья',
      icon: '👥',
      isState: false,
      defaultRank: 'Старший состава',
      defaultRole: 'Боец семьи',
      chips: [
        { label: 'Правила семей', q: 'семей' },
        { label: 'Союзы', q: 'союзов' },
        { label: 'Ограбления игроков', q: 'Ограбления игроков' },
        { label: 'Похищения', q: 'похищений' },
        { label: 'Война за КрАЗ', q: 'КрАЗ' },
        { label: 'Слив склада', q: '4.20' },
        { label: 'DM', q: 'DM' },
        { label: 'PG', q: 'PG' }
      ]
    },
    trucker: {
      name: 'Дальнобойщики / Инкассация',
      badge: '📦 Дальнобой / Инкас',
      icon: '📦',
      isState: false,
      defaultRank: 'Специалист',
      defaultRole: 'Водитель-инкассатор',
      chips: [
        { label: 'ПДД', q: 'ПДД' },
        { label: 'Ограбления дальнобоя', q: 'дальнобой' },
        { label: 'DM', q: 'DM' },
        { label: 'DB', q: 'DB' },
        { label: 'ЗЗ', q: 'ЗЗ' }
      ]
    },
    civil: {
      name: 'Гражданский',
      badge: '🚶 Гражданский',
      icon: '🚶',
      isState: false,
      defaultRank: 'Гражданин',
      defaultRole: 'Житель Москвы',
      chips: [
        { label: 'УК РФ', q: 'УК РФ' },
        { label: 'КоАП РФ', q: 'КоАП РФ' },
        { label: 'ПДД', q: 'ПДД' },
        { label: 'Общие правила', q: 'Общие правила' },
        { label: 'DM', q: 'DM' },
        { label: 'PG', q: 'PG' },
        { label: 'Зеленые зоны', q: 'ЗЗ' }
      ]
    }
  };

  // Synonyms
  const SYNONYMS = {
    'дм': ['dm', 'death match', '4.10'],
    'dm': ['дм', 'death match', '4.10'],
    'пг': ['pg', 'power gaming', '4.8'],
    'pg': ['пг', 'power gaming', '4.8'],
    'дб': ['db', 'driveby', '4.13'],
    'db': ['дб', 'driveby', '4.13'],
    'ск': ['sk', 'spawn kill', '4.14'],
    'sk': ['ск', 'spawn kill', '4.14'],
    'рк': ['rk', 'revenge kill', '4.9'],
    'rk': ['рк', 'revenge kill', '4.9'],
    'тк': ['tk', 'team kill', '4.15'],
    'tk': ['тк', 'team kill', '4.15'],
    'мг': ['mg', 'metagaming', '4.11'],
    'mg': ['мг', 'metagaming', '4.11'],
    'нрд': ['nrd', 'non rp drive', '4.12'],
    'nrd': ['нрд', 'non rp drive', '4.12'],
    'нрп': ['nrp', 'non rp', '4.1'],
    'nrp': ['нрп', 'non rp', '4.1'],
    'nonrp': ['нрп', 'nrp', 'non rp', '4.1'],
    'лрп': ['lrp', 'leave rp', '4.19'],
    'lrp': ['лрп', 'leave rp', '4.19'],
    'ппо': ['первого отката', '4.21'],
    'зз': ['зеленая зона', 'зеленой зоне', '4.1.4'],
    'зот': ['закрытых и охраняемых', '86-фз', 'охраняемых'],
    'пдд': ['правила дорожного движения', '90-фз'],
    'фсин': ['66-фз', 'тюрьма'],
    'фсб': ['78-фз', 'безопасности'],
    'мвд': ['полиции', '74-фз'],
    'полиция': ['74-фз', 'мвд'],
    'оружие': ['34-фз', 'оружии', '63'],
    'миранда': ['права', 'хранить молчание']
  };

  // User Settings with SEPARATE Static, Rank, Role, Name & View Mode
  const savedSettings = JSON.parse(localStorage.getItem('rmrp_user_settings_v4') || '{}');
  const userSettings = {
    org: savedSettings.org || 'gibdd',
    officerName: savedSettings.officerName || 'Алексей Смирнов',
    officerStatic: savedSettings.officerStatic || '41255',
    officerRank: savedSettings.officerRank || (ORG_PROFILES[savedSettings.org || 'gibdd']?.defaultRank || 'Майор'),
    officerRole: savedSettings.officerRole || (ORG_PROFILES[savedSettings.org || 'gibdd']?.defaultRole || 'Инспектор ОБ ДПС'),
    hotkey: savedSettings.hotkey || 'F10',
    defaultShort: savedSettings.defaultShort || false,
    isPinned: false
  };

  const state = {
    tab: 'all',
    query: '',
    doc: 'all',
    punish: 'all',
    limit: 60,
    bookmarks: new Set(JSON.parse(localStorage.getItem('rmrp_favs') || '[]')),
    selectedArticle: null,
    calcList: [],
    defenseExpanded: false,
    viewMode: userSettings.defaultShort ? 'short' : 'full'
  };

  // Helper: Format Title strictly as "Статья/Пункт [номер] — [Название]"
  function getFullFormattedTitle(item) {
    if (!item) return '';
    const isLaw = item.cat === 'RP';
    const prefix = isLaw ? 'Статья' : 'Пункт';
    const num = item.num ? `${prefix} ${item.num}` : '';
    let title = (item.title || '').trim();

    // Strip leading "Статья 10." or "10." or "Пункт 1.4." from raw title
    title = title.replace(/^(?:Статья|Пункт)?\s*[0-9]+(?:\.[0-9]+)*[\.:\s—-]+/i, '').trim();

    if (!title) {
      const firstLine = (item.text || '').split('\n')[0].trim();
      title = firstLine.replace(/^(?:Статья|Пункт)?\s*[0-9]+(?:\.[0-9]+)*[\.:\s—-]+/i, '').trim();
      if (title.length > 75) title = title.substring(0, 75) + '...';
    }

    if (num && title) {
      return `${num} — ${title}`;
    } else if (num) {
      return num;
    }
    return title;
  }

  // DOM Elements
  const desktopSearchInput = document.getElementById('desktopSearchInput');
  const desktopSearchClear = document.getElementById('desktopSearchClear');
  const desktopDocSelect = document.getElementById('desktopDocSelect');
  const desktopPunishSelect = document.getElementById('desktopPunishSelect');
  const articlesScrollContainer = document.getElementById('articlesScrollContainer');
  const desktopStatusFound = document.getElementById('desktopStatusFound');
  const desktopStatusHotkeyValue = document.getElementById('desktopStatusHotkeyValue');
  const desktopToast = document.getElementById('desktopToast');
  const pinToggleBtn = document.getElementById('pinToggleBtn');
  const pinStatusText = document.getElementById('pinStatusText');
  const factionHeaderTag = document.getElementById('factionHeaderTag');
  const factionHeaderIcon = document.getElementById('factionHeaderIcon');
  const factionHeaderName = document.getElementById('factionHeaderName');
  const hotkeyHeaderPill = document.getElementById('hotkeyHeaderPill');
  const factionChipsBar = document.getElementById('factionChipsBar');

  // Sidebar Profile Card Elements
  const sidebarProfileName = document.getElementById('sidebarProfileName');
  const sidebarProfileRankRole = document.getElementById('sidebarProfileRankRole');
  const sidebarProfileStatic = document.getElementById('sidebarProfileStatic');

  // Inspector Elements
  const articleInspectorView = document.getElementById('articleInspectorView');
  const inspBadgeCategory = document.getElementById('inspBadgeCategory');
  const inspBadgeDoc = document.getElementById('inspBadgeDoc');
  const inspBadgeNum = document.getElementById('inspBadgeNum');
  const inspBadgeStars = document.getElementById('inspBadgeStars');
  const inspChapter = document.getElementById('inspChapter');
  const inspTitle = document.getElementById('inspTitle');
  const inspBookmarkBtn = document.getElementById('inspBookmarkBtn');
  const defenseAccordionWrapper = document.getElementById('defenseAccordionWrapper');
  const defenseToggleBtn = document.getElementById('defenseToggleBtn');
  const defenseShieldBox = document.getElementById('defenseShieldBox');
  const defenseGrid = document.getElementById('defenseGrid');
  const articlePartsContainer = document.getElementById('articlePartsContainer');
  const articleSummaryBox = document.getElementById('articleSummaryBox');
  const summaryItemsList = document.getElementById('summaryItemsList');
  const modeBtnFull = document.getElementById('modeBtnFull');
  const modeBtnShort = document.getElementById('modeBtnShort');
  const desktopSettingsDefaultShort = document.getElementById('desktopSettingsDefaultShort');

  // Tool Views
  const toolViewBinder = document.getElementById('toolViewBinder');
  const binderCardsGrid = document.getElementById('binderCardsGrid');
  const toolViewState = document.getElementById('toolViewState');
  const toolViewCrime = document.getElementById('toolViewCrime');
  const toolViewCalc = document.getElementById('toolViewCalc');
  const toolViewSettings = document.getElementById('toolViewSettings');

  // Calculator Inputs
  const desktopCalcSelect = document.getElementById('desktopCalcSelect');
  const desktopCalcSuspect = document.getElementById('desktopCalcSuspect');
  const desktopCalcSuspectStatic = document.getElementById('desktopCalcSuspectStatic');
  const desktopCalcList = document.getElementById('desktopCalcList');
  const desktopCalcYears = document.getElementById('desktopCalcYears');
  const desktopCalcMinutes = document.getElementById('desktopCalcMinutes');
  const desktopCalcStars = document.getElementById('desktopCalcStars');
  const desktopCalcFine = document.getElementById('desktopCalcFine');
  const desktopCalcBail = document.getElementById('desktopCalcBail');
  const desktopCalcOutput = document.getElementById('desktopCalcOutput');

  // Settings Inputs
  const desktopSettingsOrg = document.getElementById('desktopSettingsOrg');
  const desktopSettingsName = document.getElementById('desktopSettingsName');
  const desktopSettingsStatic = document.getElementById('desktopSettingsStatic');
  const desktopSettingsRank = document.getElementById('desktopSettingsRank');
  const desktopSettingsRole = document.getElementById('desktopSettingsRole');
  const desktopSettingsHotkey = document.getElementById('desktopSettingsHotkey');

  // Counters
  const badgeAll = document.getElementById('badgeAll');
  const badgeRp = document.getElementById('badgeRp');
  const badgeOoc = document.getElementById('badgeOoc');
  const badgeArmyCharters = document.getElementById('badgeArmyCharters');
  const badgeFav = document.getElementById('badgeFav');

  function init() {
    applyProfile(userSettings.org);
    populateSettingsInputs();
    updateCounters();
    populateDocDropdown();
    populateCalculatorDropdown();
    bindEvents();
    renderPersonalBinder();

    const initialList = getFilteredArticles();
    if (initialList.length > 0) {
      state.selectedArticle = initialList[0];
    }

    renderArticleList();
    renderInspector();
  }

  function applyProfile(orgKey) {
    const prof = ORG_PROFILES[orgKey] || ORG_PROFILES.gibdd;
    userSettings.org = orgKey;

    if (factionHeaderIcon) factionHeaderIcon.textContent = prof.icon;
    if (factionHeaderName) factionHeaderName.textContent = prof.name;
    if (hotkeyHeaderPill) hotkeyHeaderPill.textContent = userSettings.hotkey;
    if (desktopStatusHotkeyValue) desktopStatusHotkeyValue.textContent = userSettings.hotkey;

    // Sidebar Profile Card
    if (sidebarProfileName) {
      sidebarProfileName.textContent = userSettings.officerName || 'Имя не указано';
    }
    if (sidebarProfileRankRole) {
      const rank = userSettings.officerRank || prof.defaultRank;
      const role = userSettings.officerRole || prof.defaultRole;
      sidebarProfileRankRole.textContent = `${rank} • ${role}`;
    }
    if (sidebarProfileStatic) {
      sidebarProfileStatic.textContent = userSettings.officerStatic ? `Статик: #${userSettings.officerStatic}` : 'Статик: #---';
    }

    // Army Charters Visibility: VISIBLE ONLY FOR ARMY FACTION!
    const isArmy = (orgKey === 'army');
    const sidebarBtnArmyCharters = document.getElementById('sidebarBtnArmyCharters');
    if (sidebarBtnArmyCharters) {
      sidebarBtnArmyCharters.style.display = isArmy ? 'flex' : 'none';
    }
    if (!isArmy && state.tab === 'army-charters') {
      state.tab = 'all';
      document.querySelectorAll('.sidebar-btn').forEach(btn => {
        btn.classList.toggle('active', btn.getAttribute('data-tab') === 'all');
      });
    }

    populateDocDropdown();
    updateCounters();
    renderFactionChips(prof.chips);
    renderPersonalBinder();
    updateWindowTitle();
  }

  function renderFactionChips(chips) {
    if (!factionChipsBar) return;
    factionChipsBar.innerHTML = '';
    chips.forEach(c => {
      const btn = document.createElement('button');
      btn.className = 'chip-btn';
      btn.textContent = c.label;
      btn.addEventListener('click', () => {
        desktopSearchInput.value = c.q;
        state.query = c.q;
        desktopSearchClear.style.display = 'block';
        document.querySelectorAll('.chip-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        state.limit = 60;
        const filtered = getFilteredArticles();
        if (filtered.length > 0) state.selectedArticle = filtered[0];
        renderArticleList();
        renderInspector();
      });
      factionChipsBar.appendChild(btn);
    });
  }

  function populateSettingsInputs() {
    if (desktopSettingsOrg) desktopSettingsOrg.value = userSettings.org;
    if (desktopSettingsName) desktopSettingsName.value = userSettings.officerName;
    if (desktopSettingsStatic) desktopSettingsStatic.value = userSettings.officerStatic;
    if (desktopSettingsRank) desktopSettingsRank.value = userSettings.officerRank;
    if (desktopSettingsRole) desktopSettingsRole.value = userSettings.officerRole;
    if (desktopSettingsHotkey) desktopSettingsHotkey.value = userSettings.hotkey;
    if (desktopSettingsDefaultShort) desktopSettingsDefaultShort.checked = userSettings.defaultShort || false;

    if (desktopSettingsOrg) {
      desktopSettingsOrg.addEventListener('change', () => {
        const prof = ORG_PROFILES[desktopSettingsOrg.value];
        if (prof) {
          if (desktopSettingsRank && !desktopSettingsRank.value) desktopSettingsRank.value = prof.defaultRank;
          if (desktopSettingsRole && !desktopSettingsRole.value) desktopSettingsRole.value = prof.defaultRole;
        }
      });
    }
  }

  function updateCounters() {
    const isArmy = (userSettings.org === 'army');
    let totalAll = 0, rp = 0, ooc = 0, army = 0;

    RMRP_DATA.documents.forEach(d => {
      if (d.subcat === 'Уставы ВЧ') {
        army += d.count;
        if (isArmy) totalAll += d.count;
      } else {
        totalAll += d.count;
        if (d.cat === 'RP') rp++;
        if (d.cat === 'OOC') ooc++;
      }
    });

    if (badgeAll) badgeAll.textContent = totalAll;
    if (badgeRp) badgeRp.textContent = rp;
    if (badgeOoc) badgeOoc.textContent = ooc;
    if (badgeArmyCharters) badgeArmyCharters.textContent = army;
    if (badgeFav) badgeFav.textContent = state.bookmarks.size;
  }

  function populateDocDropdown() {
    if (!desktopDocSelect) return;
    const isArmy = (userSettings.org === 'army');

    desktopDocSelect.innerHTML = '<option value="all">📚 Все документы (' + RMRP_DATA.documents.length + ')</option>';
    const armyGrp = document.createElement('optgroup');
    armyGrp.label = '🎖️ Уставы Армии (ВЧ №12132)';
    const rpGrp = document.createElement('optgroup');
    rpGrp.label = '⚖️ РП Законодательство';
    const oocGrp = document.createElement('optgroup');
    oocGrp.label = '⚡ ООС Правила';

    RMRP_DATA.documents.forEach(d => {
      const opt = document.createElement('option');
      opt.value = d.id;
      opt.textContent = `${d.short || d.title} (${d.count})`;

      if (d.subcat === 'Уставы ВЧ') {
        if (isArmy) armyGrp.appendChild(opt);
      } else if (d.cat === 'RP') {
        rpGrp.appendChild(opt);
      } else {
        oocGrp.appendChild(opt);
      }
    });

    if (isArmy && armyGrp.children.length > 0) {
      desktopDocSelect.appendChild(armyGrp);
    }
    desktopDocSelect.appendChild(rpGrp);
    desktopDocSelect.appendChild(oocGrp);
  }

  function populateDocDropdown() {
    if (!desktopDocSelect) return;
    const isArmy = (userSettings.org === 'army');

    desktopDocSelect.innerHTML = '<option value="all">📚 Все документы' + (isArmy ? '' : ' (общие)') + '</option>';
    const armyGrp = document.createElement('optgroup');
    armyGrp.label = '🎖️ Уставы Армии (ВЧ №12132)';
    const rpGrp = document.createElement('optgroup');
    rpGrp.label = '⚖️ РП Законодательство';
    const oocGrp = document.createElement('optgroup');
    oocGrp.label = '⚡ ООС Правила';

    RMRP_DATA.documents.forEach(d => {
      const opt = document.createElement('option');
      opt.value = d.id;
      opt.textContent = `${d.short || d.title} (${d.count})`;

      if (d.subcat === 'Уставы ВЧ') {
        if (isArmy) armyGrp.appendChild(opt);
      } else if (d.cat === 'RP') {
        rpGrp.appendChild(opt);
      } else {
        oocGrp.appendChild(opt);
      }
    });

    if (isArmy && armyGrp.children.length > 0) {
      desktopDocSelect.appendChild(armyGrp);
    }
    desktopDocSelect.appendChild(rpGrp);
    desktopDocSelect.appendChild(oocGrp);
  }

  // Helper: Parse years, stars, and fines from Russian legal text
  function parsePartSanction(text, defaultStars) {
    let years = 0;
    let stars = defaultStars || 0;
    let fine = 0;

    // Years
    const yMatch = text.match(/(?:сроком?|на\s+срок)\s+(одного\s+года|двух\s+лет|трех\s+лет|четырех\s+лет|пяти\s+лет|шести\s+лет|семи\s+лет|восьми\s+лет|девяти\s+лет|десяти\s+лет|пятнадцати\s+лет|двадцати\s+лет|[0-9]+\s*лет|[0-9]+\s*года?)/i);
    if (yMatch) {
      const s = yMatch[1].toLowerCase();
      if (s.includes('одно') || s.includes('1')) years = 1;
      else if (s.includes('двух') || s.includes('два') || s.includes('2')) years = 2;
      else if (s.includes('трех') || s.includes('три') || s.includes('3')) years = 3;
      else if (s.includes('четыр') || s.includes('4')) years = 4;
      else if (s.includes('пят') || s.includes('5')) years = 5;
      else if (s.includes('шест') || s.includes('6')) years = 6;
      else if (s.includes('сем') || s.includes('7')) years = 7;
      else if (s.includes('восем') || s.includes('8')) years = 8;
      else if (s.includes('девят') || s.includes('9')) years = 9;
      else if (s.includes('десят') || s.includes('10')) years = 10;
      else if (s.includes('пятнадцат') || s.includes('15')) years = 15;
      else if (s.includes('двадцат') || s.includes('20')) years = 20;
    }

    // Stars
    const stMatch = text.match(/★+/);
    if (stMatch) {
      stars = stMatch[0].length;
    }

    // Fine
    const fMatch = text.match(/штраф[а-я\s]+?([0-9\.\s]+)\s*(?:руб|₽)/i);
    if (fMatch) {
      fine = parseInt(fMatch[1].replace(/[\.\s]/g, ''), 10) || 0;
    }

    // If years is 0 but stars exist, assume years = stars
    if (years === 0 && stars > 0) {
      years = stars;
    }

    return { years, stars, fine };
  }

  // Dedicated Verified Catalog of UK RF Penal Articles and Parts
  const UK_PENAL_TITLES = {
    '37.1': { title: 'Убийство (умышленное причинение смерти)', years: 7, stars: 4, fine: 0 },
    '37.2': { title: 'Убийство при отягчающих (2+ лиц, при исполнении, из ненависти)', years: 8, stars: 4, fine: 0 },
    '38.1': { title: 'Причинение тяжкого вреда здоровью (опасного для жизни / нокаут)', years: 5, stars: 3, fine: 0 },
    '38.2': { title: 'Тяжкий вред здоровью при отягчающих (из хулиганства, группой)', years: 7, stars: 4, fine: 0 },
    '39': { title: 'Угроза убийством или причинением тяжкого вреда здоровью', years: 2, stars: 2, fine: 0 },
    '40': { title: 'Изнасилование или насильственные действия', years: 6, stars: 4, fine: 0 },
    '41.1': { title: 'Похищение человека', years: 6, stars: 3, fine: 0 },
    '41.2': { title: 'Похищение человека группой лиц / с оружием', years: 6, stars: 4, fine: 0 },
    '42': { title: 'Незаконное лишение свободы', years: 3, stars: 2, fine: 0 },
    '43': { title: 'Нарушение неприкосновенности жилища', years: 2, stars: 2, fine: 0 },
    '44': { title: 'Кража (тайное хищение чужого имущества)', years: 3, stars: 2, fine: 0 },
    '45.1': { title: 'Присвоение или растрата вверенного имущества', years: 2, stars: 2, fine: 50000 },
    '45.2': { title: 'Присвоение или растрата в крупном размере', years: 3, stars: 3, fine: 100000 },
    '46.1': { title: 'Грабеж (открытое хищение чужого имущества)', years: 4, stars: 2, fine: 0 },
    '46.2': { title: 'Грабеж с применением насилия или угрозой', years: 5, stars: 3, fine: 0 },
    '47': { title: 'Разбой (вооруженное нападение с целью хищения)', years: 6, stars: 4, fine: 0 },
    '48': { title: 'Умышленное уничтожение или повреждение чужого имущества', years: 3, stars: 2, fine: 0 },
    '48.1': { title: 'Порча государственной собственности', years: 3, stars: 2, fine: 0 },
    '49': { title: 'Неправомерное завладение транспортом (Угон)', years: 4, stars: 2, fine: 0 },
    '50': { title: 'Незаконное предпринимательство', years: 2, stars: 2, fine: 50000 },
    '53': { title: 'Террористический акт (совершение взрыва, поджога, теракта)', years: 15, stars: 4, fine: 0 },
    '54': { title: 'Несообщение о готовящемся или совершенном преступлении', years: 2, stars: 2, fine: 0 },
    '55': { title: 'Захват или удержание заложника', years: 8, stars: 4, fine: 0 },
    '56': { title: 'Заведомо ложное сообщение об акте терроризма', years: 3, stars: 2, fine: 0 },
    '57': { title: 'Организация НВФ или участие в нем', years: 7, stars: 4, fine: 0 },
    '58': { title: 'Бандитизм (создание устойчивой вооруженной группы)', years: 8, stars: 4, fine: 0 },
    '59': { title: 'Угон воздушного или водного транспорта', years: 6, stars: 4, fine: 0 },
    '60': { title: 'Организация или участие в массовых беспорядках', years: 5, stars: 3, fine: 0 },
    '61': { title: 'Хулиганство с применением оружия или предметов', years: 3, stars: 2, fine: 20000 },
    '62.1': { title: 'Незаконное проникновение на закрытый объект (ЗОТ)', years: 4, stars: 3, fine: 40000 },
    '62.2': { title: 'Проникновение на ЗОТ, сопряженное с преступлением', years: 5, stars: 3, fine: 0 },
    '62.3': { title: 'Проникновение на объект Воинской части (ВЧ)', years: 5, stars: 3, fine: 80000 },
    '62.4': { title: 'Проникновение на закрытый объект гос. служащим', years: 4, stars: 3, fine: 600000 },
    '63.1': { title: 'Незаконный оборот / открытое ношение огнестрельного оружия', years: 4, stars: 3, fine: 0 },
    '64': { title: 'Приобретение, хранение, перевозка наркотических средств', years: 5, stars: 3, fine: 0 },
    '64.1': { title: 'Незаконные производство, сбыт или пересылка наркотиков', years: 7, stars: 4, fine: 0 },
    '65': { title: 'Организация или занятие проституцией', years: 3, stars: 2, fine: 30000 },
    '66': { title: 'Жестокое обращение с животными', years: 2, stars: 2, fine: 20000 },
    '67': { title: 'Неуплата или отказ от уплаты штрафа (более 35 сек)', years: 1, stars: 1, fine: 0 },
    '68': { title: 'Нарушение ПДД, повлекшее тяжкий вред или смерть', years: 4, stars: 3, fine: 0 },
    '69': { title: 'Государственная измена', years: 15, stars: 4, fine: 0 },
    '70': { title: 'Посягательство на жизнь государственного деятеля', years: 10, stars: 4, fine: 0 },
    '71': { title: 'Вооруженный мятеж', years: 15, stars: 4, fine: 0 },
    '72': { title: 'Экстремизм, публичные призывы к экстремизму', years: 4, stars: 3, fine: 0 },
    '73': { title: 'Призывы к деятельности против безопасности государства', years: 4, stars: 3, fine: 0 },
    '74': { title: 'Разглашение государственной тайны', years: 5, stars: 3, fine: 0 },
    '75': { title: 'Незаконное получение сведений, составляющих гостайну', years: 4, stars: 3, fine: 0 },
    '76': { title: 'Злоупотребление должностными полномочиями', years: 4, stars: 2, fine: 0 },
    '77': { title: 'Превышение должностных полномочий', years: 4, stars: 2, fine: 0 },
    '78': { title: 'Неисполнение приказа', years: 3, stars: 2, fine: 0 },
    '79.1': { title: 'Получение взятки должностным лицом', years: 5, stars: 3, fine: 0 },
    '79.2': { title: 'Дача взятки должностному лицу', years: 4, stars: 2, fine: 0 },
    '80': { title: 'Халатность (неисполнение обязанностей)', years: 3, stars: 2, fine: 0 },
    '81': { title: 'Воспрепятствование правосудию и расследованию', years: 3, stars: 2, fine: 0 },
    '84': { title: 'Неуважение к суду', years: 2, stars: 2, fine: 50000 },
    '86': { title: 'Заведомо ложный донос о совершении преступления', years: 3, stars: 2, fine: 0 },
    '87': { title: 'Побег из места лишения свободы или из-под ареста', years: 5, stars: 3, fine: 0 },
    '88.1': { title: 'Неисполнение законного решения прокурора или СК', years: 3, stars: 2, fine: 0 },
    '89': { title: 'Посягательство на жизнь сотрудника правоохранительного органа', years: 8, stars: 4, fine: 0 },
    '90.1': { title: 'Применение насилия в отношении представителя власти', years: 4, stars: 3, fine: 0 },
    '91': { title: 'Оскорбление представителя власти при исполнении', years: 2, stars: 2, fine: 30000 },
    '92': { title: 'Подделка документов, штампов, печатей или бланков', years: 3, stars: 2, fine: 0 },
    '93': { title: 'Помеха деятельности сотрудника государственной власти', years: 2, stars: 2, fine: 0 },
    '94': { title: 'Присвоение полномочий должностного лица', years: 3, stars: 2, fine: 0 },
    '95': { title: 'Надругательство над гербом или флагом РФ', years: 2, stars: 2, fine: 0 }
  };

  function formatYearsRu(y) {
    if (y === 1) return '1 год';
    if (y >= 2 && y <= 4) return `${y} года`;
    return `${y} лет`;
  }

  // Populate Calculator with ALL UK RF Articles and Parts (Full Special Part)
  const calcPartsCatalog = [];

  function populateCalculatorDropdown() {
    if (!desktopCalcSelect) return;
    desktopCalcSelect.innerHTML = '<option value="">+ Выбрать статью / часть УК РФ в протокол...</option>';
    calcPartsCatalog.length = 0;

    const ukArticles = RMRP_DATA.articles
      .filter(a => a.docId === 'uk_rf')
      .sort((a, b) => (parseFloat(a.num) || 0) - (parseFloat(b.num) || 0));

    ukArticles.forEach(a => {
      const numClean = parseFloat(a.num) || 0;

      // Include all Special Part articles (from 37 to 99) or any penal articles
      if (numClean >= 37 || a.stars > 0 || (a.punishment && a.punishment.length > 0)) {
        const parts = getArticlePartsList(a);

        if (parts && parts.length > 1) {
          // Article has sub-parts (like 37.1, 37.2, 62.1, 62.2, 62.3...)
          parts.forEach(p => {
            const sanction = parsePartSanction(p.raw, a.stars);
            const partNumStr = String(p.num).trim();
            const known = UK_PENAL_TITLES[partNumStr];

            let titleDesc = known ? known.title : a.title;
            // Clean redundant prefix
            titleDesc = titleDesc.replace(/^(?:Статья|Пункт)?\s*[0-9]+(?:\.[0-9]+)*[\.:\s—-]+/i, '').trim();

            let years = known ? known.years : (sanction.years || a.stars || 1);
            let stars = known ? known.stars : (sanction.stars || a.stars || 1);
            let fine = known ? known.fine : (sanction.fine || 0);

            const partId = `${a.id}_part_${partNumStr.replace('.', '_')}`;
            const partObj = {
              id: partId,
              artNum: a.num,
              partNum: partNumStr,
              title: titleDesc,
              years: years,
              stars: stars,
              fine: fine
            };
            calcPartsCatalog.push(partObj);

            const opt = document.createElement('option');
            opt.value = partId;
            const yearsStr = formatYearsRu(partObj.years);
            const starsStr = '★'.repeat(Math.min(5, partObj.stars));
            const fineStr = partObj.fine > 0 ? `${partObj.fine.toLocaleString('ru-RU')}₽` : '';
            const details = [yearsStr, starsStr, fineStr].filter(Boolean).join(' • ');

            opt.textContent = `Ст. ${partObj.partNum} УК РФ — ${partObj.title} (${details})`;
            desktopCalcSelect.appendChild(opt);
          });
        } else {
          // Continuous article without sub-parts (e.g. 39, 40, 44, 47, 49, 53, 58, 64, 70, 77, 87, 89...)
          const artNumStr = String(a.num).trim();
          const known = UK_PENAL_TITLES[artNumStr];
          const sanction = parsePartSanction(a.text, a.stars);

          let titleDesc = known ? known.title : a.title;
          titleDesc = titleDesc.replace(/^(?:Статья|Пункт)?\s*[0-9]+(?:\.[0-9]+)*[\.:\s—-]+/i, '').trim();

          let years = known ? known.years : (sanction.years || a.stars || 1);
          let stars = known ? known.stars : (sanction.stars || a.stars || 1);
          let fine = known ? known.fine : (sanction.fine || 0);

          const partObj = {
            id: a.id,
            artNum: a.num,
            partNum: artNumStr,
            title: titleDesc,
            years: years,
            stars: stars,
            fine: fine
          };
          calcPartsCatalog.push(partObj);

          const opt = document.createElement('option');
          opt.value = a.id;
          const yearsStr = formatYearsRu(partObj.years);
          const starsStr = '★'.repeat(Math.min(5, partObj.stars));
          const fineStr = partObj.fine > 0 ? `${partObj.fine.toLocaleString('ru-RU')}₽` : '';
          const details = [yearsStr, starsStr, fineStr].filter(Boolean).join(' • ');

          opt.textContent = `Ст. ${partObj.partNum} УК РФ — ${partObj.title} (${details})`;
          desktopCalcSelect.appendChild(opt);
        }
      }
    });
  }

  function bindEvents() {
    desktopSearchInput.addEventListener('input', (e) => {
      state.query = e.target.value.trim();
      desktopSearchClear.style.display = state.query ? 'block' : 'none';
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0) state.selectedArticle = filtered[0];
      renderArticleList();
      renderInspector();
    });

    desktopSearchClear.addEventListener('click', () => {
      desktopSearchInput.value = '';
      state.query = '';
      desktopSearchClear.style.display = 'none';
      desktopSearchInput.focus();
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0) state.selectedArticle = filtered[0];
      renderArticleList();
      renderInspector();
    });

    desktopDocSelect.addEventListener('change', (e) => {
      state.doc = e.target.value;
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0) state.selectedArticle = filtered[0];
      renderArticleList();
      renderInspector();
    });

    desktopPunishSelect.addEventListener('change', (e) => {
      state.punish = e.target.value;
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0) state.selectedArticle = filtered[0];
      renderArticleList();
      renderInspector();
    });

    if (pinToggleBtn) {
      pinToggleBtn.addEventListener('click', () => {
        userSettings.isPinned = !userSettings.isPinned;
        pinToggleBtn.classList.toggle('pinned', userSettings.isPinned);
        pinStatusText.textContent = userSettings.isPinned ? 'Закреплено' : 'Закрепить';
        showToast(userSettings.isPinned ? '📌 Окно закреплено поверх всех окон' : 'Окно откреплено');
        updateWindowTitle();
      });
    }

    if (factionHeaderTag) {
      factionHeaderTag.addEventListener('click', () => {
        switchNav('settings');
      });
    }

    if (desktopCalcSelect) {
      desktopCalcSelect.addEventListener('change', (e) => {
        const id = e.target.value;
        if (!id) return;
        const partObj = calcPartsCatalog.find(p => p.id === id);
        if (partObj && !state.calcList.some(x => x.id === id)) {
          state.calcList.push(partObj);
          renderCalculator();
        }
        desktopCalcSelect.value = '';
      });
    }

    if (desktopCalcSuspect) desktopCalcSuspect.addEventListener('input', renderCalculator);
    if (desktopCalcSuspectStatic) desktopCalcSuspectStatic.addEventListener('input', renderCalculator);

    // Infinite scroll
    articlesScrollContainer.addEventListener('scroll', () => {
      if (articlesScrollContainer.scrollTop + articlesScrollContainer.clientHeight >= articlesScrollContainer.scrollHeight - 120) {
        state.limit += 30;
        renderArticleList(false);
      }
    });

    // Hotkey listener
    window.addEventListener('keydown', (e) => {
      if ((e.ctrlKey && e.key.toLowerCase() === 'k') || (e.key === '/' && document.activeElement !== desktopSearchInput)) {
        e.preventDefault();
        desktopSearchInput.focus();
        desktopSearchInput.select();
      }
      if (e.key === 'Escape' && state.query) {
        desktopSearchInput.value = '';
        state.query = '';
        desktopSearchClear.style.display = 'none';
        renderArticleList();
        renderInspector();
      }
    });
  }

  function updateWindowTitle() {
    const isMini = document.body.classList.contains('mini-mode');
    const modeTag = isMini ? '[MODE:MINI]' : '[MODE:FULL]';
    const pinTag = userSettings.isPinned ? '[PINNED]' : '';
    const hkTag = `[HK:${userSettings.hotkey || 'F10'}]`;
    document.title = `RMRP-helper — База Законов & Правил ${pinTag} ${modeTag} ${hkTag}`;
  }

  window.switchNav = function (tab) {
    // Block non-army users from army-charters tab
    if (tab === 'army-charters' && userSettings.org !== 'army') {
      state.tab = 'all';
      document.querySelectorAll('.sidebar-btn').forEach(btn => {
        btn.classList.toggle('active', btn.getAttribute('data-tab') === 'all');
      });
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0 && !filtered.some(a => state.selectedArticle && a.id === state.selectedArticle.id)) {
        state.selectedArticle = filtered[0];
      }
      renderArticleList();
      renderInspector();
      return;
    }
    state.tab = tab;
    document.querySelectorAll('.sidebar-btn').forEach(btn => {
      const bTab = btn.getAttribute('data-tab');
      btn.classList.toggle('active', bTab === tab);
      if (bTab === 'army-charters') {
        btn.classList.toggle('army-mode', tab === 'army-charters');
      }
    });

    const isTool = (tab === 'binder' || tab === 'state' || tab === 'crime' || tab === 'calc' || tab === 'settings');

    articleInspectorView.style.display = isTool ? 'none' : 'flex';
    if (toolViewBinder) toolViewBinder.classList.remove('active');
    toolViewState.classList.remove('active');
    toolViewCrime.classList.remove('active');
    toolViewCalc.classList.remove('active');
    toolViewSettings.classList.remove('active');

    if (tab === 'binder') {
      renderPersonalBinder();
      toolViewBinder.classList.add('active');
    } else if (tab === 'state') {
      toolViewState.classList.add('active');
    } else if (tab === 'crime') {
      toolViewCrime.classList.add('active');
    } else if (tab === 'calc') {
      toolViewCalc.classList.add('active');
      renderCalculator();
    } else if (tab === 'settings') {
      toolViewSettings.classList.add('active');
    } else {
      state.limit = 60;
      const filtered = getFilteredArticles();
      if (filtered.length > 0 && !filtered.some(a => state.selectedArticle && a.id === state.selectedArticle.id)) {
        state.selectedArticle = filtered[0];
      }
      renderArticleList();
      renderInspector();
    }
  };

  function getFilteredArticles() {
    const q = state.query.toLowerCase();
    const tab = state.tab;
    const doc = state.doc;
    const punish = state.punish;

    let searchTerms = [q];
    if (q && SYNONYMS[q]) {
      searchTerms = searchTerms.concat(SYNONYMS[q]);
    }

    const results = RMRP_DATA.articles.filter(item => {
      if (tab === 'army-charters' && item.subcat !== 'Уставы ВЧ') return false;
      if (tab === 'rp' && (item.cat !== 'RP' || item.subcat === 'Уставы ВЧ')) return false;
      if (tab === 'ooc' && item.cat !== 'OOC') return false;
      if (tab === 'bookmarks' && !state.bookmarks.has(item.id)) return false;
      if (doc !== 'all' && item.docId !== doc) return false;
      
      // Army documents are ONLY visible to army faction members
      if (userSettings.org !== 'army' && item.subcat === 'Уставы ВЧ') return false;


      // Punishments
      if (punish === 'stars' && !(item.stars > 0 || (item.punishment && item.punishment.includes('СПРП')))) return false;
      if (punish === 'demorgan' && !(item.punishment && /demorgan|деморган/i.test(item.punishment))) return false;
      if (punish === 'ban' && !(item.punishment && /ban|бан/i.test(item.punishment))) return false;
      if (punish === 'warn' && !(item.punishment && /warn|варн/i.test(item.punishment))) return false;
      if (punish === 'pacifist' && !(item.punishment && /pacifist|пацифист/i.test(item.punishment))) return false;

      if (q) {
        const num = (item.num || '').toLowerCase();
        const title = (item.title || '').toLowerCase();
        const docName = (item.docShort || item.docTitle || '').toLowerCase();
        const text = (item.text || '').toLowerCase();

        if (num === q || num.startsWith(q + '.')) return true;

        const matched = searchTerms.some((term) => {
          if (!term) return true;  // Empty query matches everything
          if (num === term || num.startsWith(term + '.')) return true;
          if (title.includes(term)) return true;
          if (term.length <= 3) {
            const wordRegex = new RegExp('(^|[^a-zа-я0-9])' + escapeRegExp(term) + '([^a-zа-я0-9]|$)', 'i');
            return wordRegex.test(title) || wordRegex.test(text) || docName.includes(term);
          }
          return docName.includes(term) || text.includes(term);
        });
        if (!matched) return false;
      }

      return true;
    });

    if (q) {
      results.sort((a, b) => {
        const numA = (a.num || '').toLowerCase();
        const numB = (b.num || '').toLowerCase();
        const titleA = (a.title || '').toLowerCase();
        const titleB = (b.title || '').toLowerCase();

        let scoreA = 0;
        let scoreB = 0;

        if (numA === q) scoreA += 300;
        if (numB === q) scoreB += 300;
        if (titleA.includes(q)) scoreA += 150;
        if (titleB.includes(q)) scoreB += 150;

        if (searchTerms.some(t => titleA.includes(t))) scoreA += 80;
        if (searchTerms.some(t => titleB.includes(t))) scoreB += 80;

        return scoreB - scoreA;
      });
    }

    return results;
  }

  // Render Middle Articles List
  function renderArticleList(reset = true) {
    const filtered = getFilteredArticles();
    if (desktopStatusFound) {
      desktopStatusFound.innerHTML = `Найдено: <strong>${filtered.length.toLocaleString('ru-RU')}</strong> статей`;
    }

    if (reset) {
      articlesScrollContainer.innerHTML = '';
    }

    if (filtered.length === 0) {
      articlesScrollContainer.innerHTML = `
        <div style="text-align: center; padding: 40px 10px; color: var(--text-dim); font-size: 13px;">
          <div style="font-size: 32px; margin-bottom: 8px;">🔎</div>
          Ничего не найдено
        </div>
      `;
      return;
    }

    const slice = filtered.slice(articlesScrollContainer.children.length, state.limit);
    const fragment = document.createDocumentFragment();

    slice.forEach(item => {
      const row = document.createElement('div');
      const isSelected = state.selectedArticle && state.selectedArticle.id === item.id;
      row.className = 'article-row-item' + (isSelected ? ' selected' : '');
      row.setAttribute('data-id', item.id);

      const isRP = item.cat === 'RP';

      let starsHtml = '';
      if (item.stars > 0) {
        starsHtml = `<span class="mini-badge stars">${'★'.repeat(item.stars)}</span>`;
      }

      let punishmentHtml = '';
      if (item.punishment) {
        punishmentHtml = `<div class="row-punishment">${escapeHtml(item.punishment)}</div>`;
      }

      const formattedTitle = getFullFormattedTitle(item);

      row.innerHTML = `
        <div class="row-top">
          <div class="row-tags">
            <span class="mini-badge ${isRP ? 'rp' : 'ooc'}">${isRP ? '⚖️ РП' : '⚡ ООС'}</span>
            <span class="mini-badge doc">${escapeHtml(item.docShort || item.docTitle)}</span>
            ${starsHtml}
          </div>
        </div>

        <div class="row-title">${highlightTerms(formattedTitle, state.query)}</div>
        <div class="row-preview">${escapeHtml(item.text.substring(0, 150))}</div>
        ${punishmentHtml}
      `;

      row.addEventListener('click', () => {
        document.querySelectorAll('.article-row-item').forEach(r => r.classList.remove('selected'));
        row.classList.add('selected');
        state.selectedArticle = item;
        state.defenseExpanded = false;
        renderInspector();
      });

      fragment.appendChild(row);
    });

    articlesScrollContainer.appendChild(fragment);
  }

  // Render Full Inspector (Right Pane)
  function renderInspector() {
    const item = state.selectedArticle;
    if (!item) {
      inspTitle.textContent = 'Выберите статью из списка';
      articlePartsContainer.innerHTML = '';
      defenseAccordionWrapper.style.display = 'none';
      return;
    }

    const isRP = item.cat === 'RP';
    inspBadgeCategory.className = 'mini-badge ' + (isRP ? 'rp' : 'ooc');
    inspBadgeCategory.textContent = isRP ? '⚖️ РП ЗАКОНОДАТЕЛЬСТВО' : '⚡ ООС ПРАВИЛА ПРОЕКТА';

    inspBadgeDoc.textContent = item.docTitle || item.docShort;

    // FIX BADGE: Always "Статья" for RP laws, "Пункт" for OOC rules!
    inspBadgeNum.textContent = (isRP ? 'Статья ' : 'Пункт ') + item.num;

    if (item.stars > 0) {
      inspBadgeStars.style.display = 'inline-flex';
      inspBadgeStars.textContent = `${item.stars} ★ (${'★'.repeat(item.stars)})`;
    } else {
      inspBadgeStars.style.display = 'none';
    }

    inspChapter.textContent = item.chapter || item.docTitle;

    // EXACT FORMAT: [Статья/Пункт] [Номер] — [Название]
    inspTitle.textContent = getFullFormattedTitle(item);

    const isFav = state.bookmarks.has(item.id);
    inspBookmarkBtn.textContent = isFav ? '⭐ В избранном' : '☆ В избранное';
    inspBookmarkBtn.classList.toggle('pinned', isFav);

    // Update view mode buttons & visibility
    if (modeBtnFull && modeBtnShort) {
      modeBtnFull.classList.toggle('active', state.viewMode === 'full');
      modeBtnShort.classList.toggle('active', state.viewMode === 'short');
    }

    const parts = getArticlePartsList(item);

    if (state.viewMode === 'short') {
      articleSummaryBox.style.display = 'flex';
      articlePartsContainer.style.display = 'none';
      renderArticleSummary(item, parts);
    } else {
      articleSummaryBox.style.display = 'none';
      articlePartsContainer.style.display = 'flex';
      renderArticleParts(item, parts);
    }

    // 2. Render Collapsible Defense Shield (Only when clicked!)
    renderDefenseShield(item);
  }

  // Set Article View Mode (Full vs Shortened)
  window.setArticleViewMode = function (mode) {
    state.viewMode = mode;
    if (state.selectedArticle) {
      renderInspector();
    }
  };

  // Robust Extractor for Article Parts
  function getArticlePartsList(item) {
    let text = (item.text || '').trim();
    if (!text) return [];

    // Remove zero-width spaces and clean text
    text = text.replace(/[\u200B\uFEFF\u00A0]/g, ' ');

    // Normalize newlines before any glued part numbers
    text = text.replace(/([A-Za-zА-Яа-я.:;!?])([0-9]+\.[0-9]+(?:\.[0-9]+)?\.)/g, '$1\n\n$2');

    const matches = [];
    const regex = /(?:^|\n)\s*([0-9]+\.[0-9]+(?:\.[0-9]+)?)\.\s+/g;
    let m;
    while ((m = regex.exec(text)) !== null) {
      matches.push({
        num: m[1],
        index: m.index
      });
    }

    if (matches.length > 0) {
      const parts = [];
      for (let k = 0; k < matches.length; k++) {
        const start = matches[k].index;
        const end = (k + 1 < matches.length) ? matches[k + 1].index : text.length;
        const rawChunk = text.substring(start, end).trim();
        const body = rawChunk.replace(/^[0-9]+\.[0-9]+(?:\.[0-9]+)?\.\s*/, '').trim();

        parts.push({
          num: matches[k].num,
          body: body,
          raw: rawChunk
        });
      }
      return parts;
    }

    return [];
  }

  // 📑 RENDER STRUCTURED ARTICLE PARTS (ВЫСОКОЧИТАЕМЫЙ ДИЗАЙН БЕЗ СКЛЕЙКИ)
  function renderArticleParts(item, parts) {
    articlePartsContainer.innerHTML = '';
    const text = (item.text || '').trim();

    if (parts && parts.length > 0) {
      parts.forEach((p) => {
        const card = document.createElement('div');
        card.className = 'part-card';

        // Check for sub-points: either "1)", "2)" or "а)", "б)"
        let mainText = p.body;
        const subItems = [];

        // Split sub-items by numbered or lettered parenthesis
        const subRegex = /(?:^|\n)\s*([0-9]+|[а-я])\)\s+([\s\S]*?)(?=(?:\n\s*(?:[0-9]+|[а-я])\)\s+|\Z))/gi;
        let sm;
        let firstSubIndex = -1;

        while ((sm = subRegex.exec(p.body)) !== null) {
          if (firstSubIndex === -1) firstSubIndex = sm.index;
          subItems.push({
            label: sm[1],
            text: sm[2].trim()
          });
        }

        if (subItems.length > 0 && firstSubIndex >= 0) {
          mainText = p.body.substring(0, firstSubIndex).trim();
        }

        let subItemsHtml = '';
        if (subItems.length > 0) {
          subItemsHtml = '<div class="sub-item-list">';
          subItems.forEach(si => {
            subItemsHtml += `
              <div class="sub-item-row">
                <span class="sub-num-badge">${escapeHtml(si.label)}</span>
                <span>${escapeHtml(si.text)}</span>
              </div>
            `;
          });
          subItemsHtml += '</div>';
        }

        // Sanction highlight
        let punHtml = '';
        const punMatch = p.raw.match(/(наказывается[^\.\n]+(?:\(СПРП[^\)]+\))?|\[.*?\])/i);
        if (punMatch) {
          punHtml = `
            <div class="part-punish-pill">
              <span>⚖️</span>
              <span>${escapeHtml(punMatch[1])}</span>
            </div>
          `;
        }

        const fullPartToCopy = `Ст. ${item.num} (ч. ${p.num}) ${item.docShort || ''}: ${p.raw}`;

        card.innerHTML = `
          <div class="part-card-header">
            <span class="part-num-badge">Часть ${p.num}</span>
            <div style="display: flex; gap: 6px;">
              <button class="btn-copy-part" style="color: var(--accent-amber);" title="Добавить эту часть в калькулятор ареста" onclick="addPartToCalcFromCard('${item.id}', '${p.num}')">
                🧮 В протокол
              </button>
              <button class="btn-copy-part" title="Скопировать только эту часть" onclick="copyPartText(${JSON.stringify(fullPartToCopy)})">
                📋 Скопировать часть
              </button>
            </div>
          </div>
          <div class="part-body-text">
            <div>${escapeHtml(mainText)}</div>
            ${subItemsHtml}
          </div>
          ${punHtml}
        `;

        articlePartsContainer.appendChild(card);
      });
    } else {
      // Single continuous article without numbered parts
      const card = document.createElement('div');
      card.className = 'part-card';

      const paragraphs = text.split(/\n\n+/);
      let paragraphsHtml = '';

      paragraphs.forEach(p => {
        p = p.trim();
        if (!p) return;

        // Sub items check
        const subRegex = /(?:^|\n)\s*([0-9]+|[а-я])\)\s+([\s\S]*?)(?=(?:\n\s*(?:[0-9]+|[а-я])\)\s+|\Z))/gi;
        const subItems = [];
        let sm;
        let firstSubIndex = -1;

        while ((sm = subRegex.exec(p)) !== null) {
          if (firstSubIndex === -1) firstSubIndex = sm.index;
          subItems.push({
            label: sm[1],
            text: sm[2].trim()
          });
        }

        if (subItems.length > 0 && firstSubIndex >= 0) {
          const intro = p.substring(0, firstSubIndex).trim();
          paragraphsHtml += `<div style="margin-bottom: 8px;">${escapeHtml(intro)}</div>`;
          paragraphsHtml += '<div class="sub-item-list">';
          subItems.forEach(si => {
            paragraphsHtml += `
              <div class="sub-item-row">
                <span class="sub-num-badge">${escapeHtml(si.label)}</span>
                <span>${escapeHtml(si.text)}</span>
              </div>
            `;
          });
          paragraphsHtml += '</div>';
        } else {
          paragraphsHtml += `<div style="margin-bottom: 8px;">${escapeHtml(p)}</div>`;
        }
      });

      let punHtml = '';
      if (item.punishment) {
        punHtml = `
          <div class="part-punish-pill">
            <span>⚖️</span>
            <span>Наказание: ${escapeHtml(item.punishment)}</span>
          </div>
        `;
      }

      const prefix = item.cat === 'RP' ? 'Статья ' : 'Пункт ';

      let addToCalcBtn = '';
      if (item.docId === 'uk_rf' || item.stars > 0 || item.punishment) {
        addToCalcBtn = `
          <button class="btn-copy-part" style="color: var(--accent-amber);" title="Добавить эту статью в протокол ареста" onclick="addPartToCalcFromCard('${item.id}', '${item.num}')">
            🧮 В протокол
          </button>
        `;
      }

      card.innerHTML = `
        <div class="part-card-header">
          <span class="part-num-badge">${prefix + item.num}</span>
          <div style="display: flex; gap: 6px;">
            ${addToCalcBtn}
            <button class="btn-copy-part" title="Скопировать статью" onclick="copyCurrentShort()">
              📋 Скопировать
            </button>
          </div>
        </div>
        <div class="part-body-text">
          ${paragraphsHtml}
        </div>
        ${punHtml}
      `;

      articlePartsContainer.appendChild(card);
    }
  }

  // ⚡ RENDER SHORTENED ARTICLE SUMMARY WITH PER-PART BREAKDOWN
  function renderArticleSummary(item, parts) {
    if (!summaryItemsList) return;
    summaryItemsList.innerHTML = '';

    const summary = generateArticleSummary(item);
    if (!summary) return;

    // 1. General Overview Rows
    if (summary.essence) {
      const row = document.createElement('div');
      row.className = 'summary-item-row';
      row.innerHTML = `
        <span class="summary-item-icon">🎯</span>
        <div><strong class="summary-item-label">Суть нормы:</strong> ${escapeHtml(summary.essence)}</div>
      `;
      summaryItemsList.appendChild(row);
    }

    if (summary.limits) {
      const row = document.createElement('div');
      row.className = 'summary-item-row';
      row.innerHTML = `
        <span class="summary-item-icon">⏱️</span>
        <div><strong class="summary-item-label" style="color: var(--accent-blue);">Сроки и ограничения:</strong> ${escapeHtml(summary.limits)}</div>
      `;
      summaryItemsList.appendChild(row);
    }

    if (summary.punishment) {
      const row = document.createElement('div');
      row.className = 'summary-item-row';
      row.innerHTML = `
        <span class="summary-item-icon">⚖️</span>
        <div><strong class="summary-item-label" style="color: var(--accent-red);">Наказание / Санкция:</strong> ${escapeHtml(summary.punishment)}</div>
      `;
      summaryItemsList.appendChild(row);
    }

    if (summary.exception) {
      const row = document.createElement('div');
      row.className = 'summary-item-row';
      row.innerHTML = `
        <span class="summary-item-icon">⚡</span>
        <div><strong class="summary-item-label" style="color: var(--accent-green);">Главное исключение:</strong> ${escapeHtml(summary.exception)}</div>
      `;
      summaryItemsList.appendChild(row);
    }

    // 2. 🔹 PER-PART CONDENSED BREAKDOWN (КРАТКО ПРО КАЖДУЮ ЧАСТЬ С ПУНКТАМИ)
    const partsSummaries = generatePartsSummaries(item, parts);
    if (partsSummaries && partsSummaries.length > 0) {
      const partsSection = document.createElement('div');
      partsSection.className = 'summary-parts-section';

      const secTitle = document.createElement('div');
      secTitle.className = 'summary-section-title';
      secTitle.innerHTML = `<span>📑</span> Краткая выжимка по частям (${partsSummaries.length} частей):`;
      partsSection.appendChild(secTitle);

      partsSummaries.forEach(ps => {
        const pCard = document.createElement('div');
        pCard.className = 'summary-part-card';

        let bulletsHtml = '';
        if (ps.bullets && ps.bullets.length > 0) {
          bulletsHtml = '<div class="summary-part-bullets">';
          ps.bullets.forEach(b => {
            bulletsHtml += `
              <div class="summary-bullet-row">
                <span class="summary-bullet-icon">•</span>
                <span>${escapeHtml(b)}</span>
              </div>
            `;
          });
          bulletsHtml += '</div>';
        }

        pCard.innerHTML = `
          <div class="summary-part-card-header">
            <span class="summary-part-badge">Часть ${escapeHtml(ps.num)}</span>
            <span style="font-size: 11.5px; font-weight: 700; color: #fff;">${escapeHtml(ps.topic)}</span>
          </div>
          ${bulletsHtml}
          ${ps.punishment ? `<div style="font-size: 11.5px; color: #fca5a5; font-weight: 600; margin-top: 4px;">⚖️ ${escapeHtml(ps.punishment)}</div>` : ''}
        `;

        partsSection.appendChild(pCard);
      });

      summaryItemsList.appendChild(partsSection);
    }
  }

  // Generate Part-by-Part Short Summaries
  function generatePartsSummaries(item, parts) {
    if (!parts || parts.length === 0) return [];
    const docId = item.docId || '';
    const num = (item.num || '').trim();

    // 1. Handcrafted summaries for key articles
    if (docId === 'pk_rf' && num === '7') {
      return [
        {
          num: '7.1',
          topic: '11 Оснований для задержания',
          bullets: [
            '1. Застигнут при совершении правонарушения на месте',
            '2. Указали 3+ очевидца или есть следы на одежде/теле',
            '3. Производство допроса приводом (Ст. 39 УПК)',
            '4. Лицо скрывает внешность (маска) и отказывается показать документы',
            '5. Неоплата штрафа по Ст. 67 УК в течение 35 секунд',
            '6. Нахождение лица в розыске (лист СПРП)',
            '7. Видеозапись от потерпевшего / очевидца или ориентировка в рации',
            '8. Задержание ФСО на закрытых и охраняемых объектах'
          ]
        },
        {
          num: '7.2',
          topic: 'Задержание до выяснения личности',
          bullets: [
            'Если человек в маске без документов и не подозревается в преступлении со сроком — составить админ. протокол и немедленно отпустить!'
          ]
        },
        {
          num: '7.3',
          topic: 'Система СПРП (Приоритет розыска)',
          bullets: [
            'Классификация правонарушений по степени общественной опасности и очередности реагирования.'
          ]
        }
      ];
    } else if (docId === 'pk_rf' && num === '15') {
      return [
        {
          num: '15.1',
          topic: 'Обязанности перед адвокатом',
          bullets: [
            'Назвать адвокату статьи и предоставить видеофиксацию совершения правонарушения по его запросу.'
          ]
        },
        {
          num: '15.2',
          topic: 'Обязанности перед СК и прокуратурой',
          bullets: [
            'Предоставить полную видеозапись задержания и ОРМ. Прокурор / следователь СК оценивают законность и могут прекратить задержание.'
          ]
        },
        {
          num: '15.3 & 15.4',
          topic: 'Предоставление руководству и суду',
          bullets: [
            'Предоставить видеозапись руководству задержанного гос. служащего и в суд по судебному акту.'
          ]
        },
        {
          num: '15.5 & 15.6',
          topic: 'СРОКИ ПРЕДОСТАВЛЕНИЯ ЗАПИСИ (Критично)',
          bullets: [
            '⏱️ Органам СК и прокуратуры — не позднее 72 часов.',
            '⏱️ Адвокату задержанного и руководству — не позднее 24 часов.'
          ]
        },
        {
          num: '15.7',
          topic: 'Доступ к доказательствам',
          bullets: [
            'Доступ имеют только уполномоченные лица по официальному устному или письменному запросу.'
          ]
        }
      ];
    } else if (docId === 'pk_rf' && num === '13') {
      return [
        {
          num: '13.1',
          topic: 'Решение и личное дело',
          bullets: [
            'Сотрудник оформляет задержание и заполняет личное дело с инкриминируемыми статьями.'
          ]
        },
        {
          num: '13.2',
          topic: 'Уголовный штраф вместо ареста',
          bullets: [
            'Вправе заменить арест на штраф (если предусмотрено статьёй УК). При отказе оплатить — арест в КПЗ.'
          ]
        },
        {
          num: '13.3 & 13.4',
          topic: 'Передача дела в ФСБ по тяжким статьям',
          bullets: [
            'Обязан вызвать ФСБ по рации департамента (Ст. 53, 55, 72-78 УК). Ожидание ответа — 5 минут, ожидания прибытия — 5 минут. При неприбытии оформляет сам.'
          ]
        },
        {
          num: '13.5',
          topic: 'Оперативные группы',
          bullets: [
            'Создаются приказом начальника органа или постановлением прокурора.'
          ]
        }
      ];
    } else if (docId === 'uk_rf' && num === '37') {
      return [
        {
          num: '37.1',
          topic: 'Убийство без отягчающих',
          bullets: ['Умышленное причинение смерти человеку.'],
          punishment: '7 лет лишения свободы (4★)'
        },
        {
          num: '37.2',
          topic: 'Отягчающие обстоятельства',
          bullets: ['Убийство двух и более лиц, лица при исполнении служебного долга, либо по мотивам ненависти.'],
          punishment: '8 лет лишения свободы (4★)'
        }
      ];
    } else if (docId === 'army_stroy') {
      return [
        {
          num: '21',
          topic: 'Строевая стойка ("СТАНОВИСЬ", "СМИРНО")',
          bullets: [
            'Стоять прямо, пятки вместе, носки на ширину ступни, грудь приподнять, руки ладонями внутрь прижаты к бедрам.',
            'Принимается также без команды: при докладе, исполнении гимна РФ, отдании приказа и воинском приветствии.'
          ]
        },
        {
          num: '22',
          topic: 'Команды "ВОЛЬНО" и "ЗАПРАВИТЬСЯ"',
          bullets: [
            'По "ВОЛЬНО" — ослабить ногу в колене, не сходить с места, не разговаривать.',
            'По "ЗАПРАВИТЬСЯ" — поправить обмундирование и оружие, не покидая строя.'
          ]
        },
        {
          num: '23',
          topic: 'Повороты на месте',
          bullets: [
            'Напра-ВО, Нале-ВО, Кру-ГОМ. Выполняются строго в два приёма на каблуке и носке.'
          ]
        },
        {
          num: '27-28',
          topic: 'Выход из строя и подход к начальнику',
          bullets: [
            'Услышав фамилию: ответить "Я", по команде "Выйти" — ответить "Есть", строевым шагом подойти за 2-3 шага и доложить.',
            'Возвращение в строй: приложить руку к головному убору, ответить "Есть" и кратчайшим путем занять свое место.'
          ]
        },
        {
          num: '30',
          topic: 'Ответ на благодарность командования',
          bullets: [
            'Благодарность строю/подразделению: троекратное "Ура!".',
            'Благодарность лично военнослужащему: отдача чести с фразой "Служу России!".'
          ]
        }
      ];
    } else if (docId === 'army_kps') {
      return [
        {
          num: '1.14 & 1.16',
          topic: 'Пропускной режим части',
          bullets: [
            'Запрещен въезд на личных автомобилях, не внесённых в реестр части.',
            'Разовые пропуска на территорию ВЧ вправе оформлять ИСКЛЮЧИТЕЛЬНО командир бригады.'
          ]
        },
        {
          num: '3.2 & 3.4',
          topic: 'Обязанности и запреты на посту',
          bullets: [
            'Обязательно: включенный нагрудный видеорегистратор (боди-камера), рация на общей частоте и табельное оружие.',
            'Запрещено: отвлекаться в телефон, убирать оружие из рук, покидать пост без разрешения, снимать головной убор.'
          ]
        },
        {
          num: '3.10',
          topic: 'КПП №1 и КПП №2 (Обязанности постового)',
          bullets: [
            'Проверка документов у всех входящих/выходящих лиц, проверка разовых пропусков, осмотр транспорта.',
            'При обращении к гражданам: представиться (звание, фамилия, должность), по требованию показать удостоверение.'
          ]
        },
        {
          num: '3.10.10',
          topic: 'Беспрепятственный проезд через КПП',
          bullets: [
            'Комбриг, его заместители, начальник штаба бригады.',
            'Военная полиция (УВП) и Силы специальных операций (ССО).',
            'Военные колонны снабжения (от 3 машин) и правительственные кортежи.'
          ]
        },
        {
          num: '3.19 & 3.20',
          topic: 'Ограничения по званиям на КПП',
          bullets: [
            'Рядовым ЗАПРЕЩЕНО заступать на караульную службу на КПП.',
            'Ефрейторам заступать на КПП разрешено ТОЛЬКО после успешной сдачи общего экзамена.'
          ]
        }
      ];
    }

    // 2. Generic Algorithmic Breakdown for Any Other Multi-Part Article
    return parts.map(p => {
      let topic = '';
      const bullets = [];

      // Look for sub items inside part
      const subRegex = /(?:^|\n)\s*([0-9]+|[а-я])\)\s+([\s\S]*?)(?=(?:\n\s*(?:[0-9]+|[а-я])\)\s+|\Z))/gi;
      let sm;
      while ((sm = subRegex.exec(p.body)) !== null) {
        let bText = sm[2].trim().replace(/\n+/g, ' ');
        if (bText.length > 120) bText = bText.substring(0, 120) + '...';
        bullets.push(`${sm[1]}) ${bText}`);
      }

      // If no sub items, extract operative sentence
      if (bullets.length === 0) {
        let clean = p.body.replace(/в соответствии с законодательством Российской Федерации/gi, '');
        clean = clean.replace(/настоящего Кодекса/gi, '');
        const sents = clean.split(/(?<=[.?!])\s+/).filter(s => s.trim().length > 10);
        let s1 = (sents[0] || p.body).trim();
        if (s1.length > 180) s1 = s1.substring(0, 180) + '...';
        bullets.push(s1);
      }

      // Punishment detection
      let pun = '';
      const punMatch = p.raw.match(/(наказывается[^\.\n]+(?:\(СПРП[^\)]+\))?|\[.*?\])/i);
      if (punMatch) {
        pun = punMatch[1];
      }

      topic = `Часть ${p.num}`;

      return {
        num: p.num,
        topic: topic,
        bullets: bullets.slice(0, 8),
        punishment: pun
      };
    });
  }

  // Copy Shortened Summary
  window.copyCurrentSummary = function () {
    const art = state.selectedArticle;
    if (!art) return;
    const titleFormatted = getFullFormattedTitle(art);
    const summary = generateArticleSummary(art);
    const parts = getArticlePartsList(art);
    const partsSummaries = generatePartsSummaries(art, parts);

    let textToCopy = `${art.docShort || art.docTitle}, ${titleFormatted} (Кратко):\n• Суть: ${summary.essence || art.title}`;
    if (summary.limits) textToCopy += `\n• Сроки: ${summary.limits}`;
    if (summary.punishment) textToCopy += `\n• Наказание: ${summary.punishment}`;
    if (summary.exception) textToCopy += `\n• Исключение: ${summary.exception}`;

    if (partsSummaries && partsSummaries.length > 0) {
      textToCopy += `\n\nВыжимка по частям:`;
      partsSummaries.forEach(ps => {
        textToCopy += `\n🔹 Ч. ${ps.num} (${ps.topic}): ${ps.bullets.slice(0, 3).join('; ')}`;
      });
    }

    navigator.clipboard.writeText(textToCopy).then(() => {
      showToast('Краткая суть статьи и её частей скопирована!');
    });
  };

  // Generate Smart Article Summary
  function generateArticleSummary(item) {
    if (!item) return null;
    const docId = item.docId || '';
    const num = (item.num || '').trim();
    const title = item.title || '';
    const text = item.text || '';

    let essence = '';
    let limits = '';
    let punishment = item.punishment || '';
    let exception = '';

    // Curated high-precision summaries for key RP articles
    if (docId === 'pk_rf' && num === '15') {
      essence = 'Сотрудник, производивший задержание, обязан огласить прибывшему адвокату инкриминируемые статьи и предоставить полную непрерывную видеофиксацию совершения лицом правонарушения.';
      limits = 'Органам СК и прокуратуры — в течение не позднее 72 часов. Адвокату задержанного и руководству — не позднее 24 часов с момента окончания процессуальных действий.';
      exception = 'Доступ к доказательствам имеют только уполномоченные лица в рамках официального запроса (устного или письменного).';
    } else if (docId === 'pk_rf' && num === '13') {
      essence = 'Сотрудник полиции выносит решение о задержании и заполняет личное дело. Вправе назначить уголовный штраф вместо ареста. По тяжким статьям (53, 55, 72-78 УК РФ) обязан вызвать ФСБ.';
      limits = 'Время ожидания ответа от ФСБ на гос. волне — 5 минут, время ожидания прибытия — 5 минут. При неприбытии сотрудник вправе продолжить процессуальные действия сам.';
      exception = 'Уголовный штраф вместо ареста назначается на усмотрение сотрудника (или по решению прокурора/СК).';
    } else if (docId === 'pk_rf' && num === '12') {
      essence = 'Порядок задержания включает 7 обязательных шагов: 1) представиться/показать жетон, 2) надеть наручники, 3) назвать причину и статью, 4) зачитать Миранду, 5) первичный обыск на оружие, 6) посадка в патруль и доставка в КПЗ, 7) вторичный обыск и арест.';
      exception = 'Нарушение порядка делает задержание незаконным и влечет ответственность сотрудника.';
    } else if (docId === 'uk_rf' && num === '37') {
      essence = 'Умышленное причинение смерти другому человеку.';
      punishment = 'ч. 1 — 7 лет (4★), ч. 2 (двух и более лиц, при исполнении, из ненависти) — 8 лет (4★).';
      exception = 'Ст. 17 УК РФ: Необходимая оборона (защита жизни при угрозе оружием не является преступлением).';
    } else if (docId === 'uk_rf' && num === '62') {
      essence = 'Незаконное проникновение или нахождение на объекте, закрытом для общего доступа (ЗОТ).';
      punishment = 'Штраф 40.000 руб или 4 года (3★). На территории воинской части — штраф 80.000 руб или 5 лет (3★).';
      exception = 'Сотрудник обязан сначала выдвинуть законное требование покинуть закрытую территорию (1-2 стадия силы).';
    } else if (docId === 'uk_rf' && num === '63') {
      essence = 'Незаконное открытое ношение огнестрельного оружия в руках или хранение без действующей лицензии.';
      punishment = 'Лишение свободы на срок 4 года (3★) + конфискация оружия.';
      exception = 'При наличии лицензии ношение в кобуре/за спиной на предохранителе полностью законно.';
    } else if (docId === 'uk_rf' && num === '64') {
      essence = 'Приобретение, хранение, перевозка наркотических средств или прекурсоров.';
      punishment = 'Лишение свободы на срок 3-4 года (2★ или 3★) + конфискация.';
      exception = 'Требуется химическая экспертиза ЦГБ для доказательства состава вещества.';
    } else if (docId === 'uk_rf' && num === '79') {
      essence = 'Получение или дача взятки должностному лицу лично или через посредника.';
      punishment = 'Лишение свободы на срок 5 лет (3★) + увольнение со службы.';
    } else if (docId === 'uk_rf' && num === '91') {
      essence = 'Публичное оскорбление представителя власти при исполнении им своих служебных обязанностей.';
      punishment = 'Штраф 30.000 руб или лишение свободы на 2 года (2★).';
    } else if (num === '4.10' || title.toLowerCase().includes('death match')) {
      essence = 'Убийство или нанесение урона игроку / его транспорту без веской IC причины.';
      punishment = 'Pacifist 420 минут (Mass DM — Demorgan 720-1440 мин / Ban 7 дней).';
      exception = 'Разрешено при: 1) нанесении урона, 2) 3 требованиях с оружием, 3) угоне авто, 4) проникновении на ВЧ/ФСИН, 5) отбитии члена своей фракции/семьи.';
    } else if (num === '4.8' || title.toLowerCase().includes('power gaming')) {
      essence = 'Поведение с игнорированием ценности своей жизни: нападение 1 против 2+, доставание оружия под прицелом, игнорирование угрозы.';
      punishment = 'Demorgan 90-120 минут / Warn.';
      exception = 'Разрешено отбивать членов своей или союзной фракции / семьи во время задержания БЕЗ ограничений по числу!';
    } else if (num === '4.12' || title.toLowerCase().includes('drive')) {
      essence = 'Вождение транспорта в невозможных условиях: таран легковым авто грузовика, езда по полям на легковых авто, встречка.';
      exception = 'Езда по полям официально разрешена на 213 внедорожниках из специального списка правила 4.12.';
    } else if (num === '4.19' || title.toLowerCase().includes('leave')) {
      essence = 'Уход от РП ситуации любыми способами: выход с сервера, уход в АФК, интерьер или воду при задержании / перестрелке.';
      punishment = 'Demorgan 1440 минут (24 часа) / Warn.';
    } else if (num === '4.21' || title.toLowerCase().includes('откат')) {
      essence = 'Право каждого игрока на откат 1 случайного действия без согласия второй стороны (случайный удар, опечатка в /me), если отписали в /b чат.';
    } else {
      // Generic Algorithmic Summary for Any Other Article
      let clean = text.replace(/([0-9]+\.[0-9]+(?:\.[0-9]+)?\.)/g, '').trim();
      clean = clean.replace(/в соответствии с законодательством Российской Федерации/gi, '');
      clean = clean.replace(/в соответствии с настоящим Кодексом/gi, '');
      clean = clean.replace(/настоящего Кодекса/gi, '');
      clean = clean.replace(/Российской Федерации/gi, 'РФ');

      const sentences = clean.split(/(?<=[.?!])\s+/).filter(s => s.trim().length > 10);
      essence = sentences.slice(0, 2).join(' ').trim();
      if (essence.length > 250) essence = essence.substring(0, 250) + '...';

      const timeMatch = text.match(/([0-9]+\s*(?:минут|часов|дней|суток|секунд))/i);
      if (timeMatch) {
        limits = `Срок: ${timeMatch[1]}.`;
      }
    }

    return { essence, limits, punishment, exception };
  }

  // Copy Shortened Summary
  window.copyCurrentSummary = function () {
    const art = state.selectedArticle;
    if (!art) return;
    const titleFormatted = getFullFormattedTitle(art);
    const summary = generateArticleSummary(art);

    let textToCopy = `${art.docShort || art.docTitle}, ${titleFormatted} (Кратко):\n• Суть: ${summary.essence || art.title}`;
    if (summary.limits) textToCopy += `\n• Сроки: ${summary.limits}`;
    if (summary.punishment) textToCopy += `\n• Наказание: ${summary.punishment}`;
    if (summary.exception) textToCopy += `\n• Исключение: ${summary.exception}`;

    navigator.clipboard.writeText(textToCopy).then(() => {
      showToast('Краткая суть статьи скопирована в буфер!');
    });
  };

  // Toggle Defense Accordion
  window.toggleDefenseAccordion = function () {
    state.defenseExpanded = !state.defenseExpanded;
    if (defenseToggleBtn) {
      defenseToggleBtn.classList.toggle('expanded', state.defenseExpanded);
    }
    if (defenseShieldBox) {
      defenseShieldBox.classList.toggle('expanded', state.defenseExpanded);
      defenseShieldBox.style.display = state.defenseExpanded ? 'flex' : 'none';
    }
  };

  function renderDefenseShield(item) {
    defenseGrid.innerHTML = '';

    const defenses = getDefensesForItem(item);
    if (!defenses || defenses.length === 0) {
      defenseAccordionWrapper.style.display = 'none';
      return;
    }

    defenseAccordionWrapper.style.display = 'flex';
    state.defenseExpanded = false; // ALWAYS HIDDEN BY DEFAULT!
    if (defenseToggleBtn) defenseToggleBtn.classList.remove('expanded');
    if (defenseShieldBox) {
      defenseShieldBox.classList.remove('expanded');
      defenseShieldBox.style.display = 'none';
    }

    defenses.forEach(d => {
      const card = document.createElement('div');
      card.className = 'defense-item-card';
      card.innerHTML = `
        <h4><span>${d.icon || '🛡️'}</span> ${escapeHtml(d.title)}</h4>
        <p>${escapeHtml(d.desc)}</p>
      `;
      defenseGrid.appendChild(card);
    });
  }

  function getDefensesForItem(item) {
    const list = [];
    const num = (item.num || '').trim();
    const docId = item.docId || '';
    const title = (item.title || '').toLowerCase();

    // Specific UK RF defenses
    if (docId === 'uk_rf') {
      if (num === '37' || title.includes('убийство')) {
        list.push({
          icon: '⚔️',
          title: 'Самооборона (Ст. 17 УК РФ)',
          desc: 'Если оппонент первым открыл огонь, нанёс урон или держал на прицеле — причинение смерти является необходимой обороной. Требуйте откат ситуации!'
        });
        list.push({
          icon: '🔬',
          title: 'Отсутствие баллистики и смывов',
          desc: 'Сотрудник обязан доказать причастность. Требуйте РП смывы пороховых газов с рук и баллистическую экспертизу гильз. Нет гильз с вашего оружия — нет состава!'
        });
        list.push({
          icon: '📜',
          title: 'Смягчающие обстоятельства (Ст. 27)',
          desc: 'Противоправность или провокационное поведение потерпевшего снижает срок на 1-2 звезды или дает право на залог.'
        });
      } else if (num === '62' || title.includes('проникновение')) {
        list.push({
          icon: '🛑',
          title: 'Нарушение стадий силы сотрудником',
          desc: 'По закону сотрудник ОБЯЗАН был сначала сделать устное предупреждение покинуть территорию (1-я и 2-я стадия силы). Арест без требования — незаконен!'
        });
        list.push({
          icon: '💰',
          title: 'Право на штраф 40.000 руб вместо срока!',
          desc: 'Санкция статьи 62.1 УК РФ предусматривает альтернативу: штраф 40.000 руб. Вы имеете законное право оплатить штраф через адвоката и не садиться!'
        });
        list.push({
          icon: '🚧',
          title: 'Отсутствие предупредительных знаков',
          desc: 'Если на въезде/входе не было закрытого шлагбаума или предупреждающей таблички — умысел отсутствует (заблудился).'
        });
      } else if (num === '63' || title.includes('оружи')) {
        list.push({
          icon: '🔫',
          title: 'Действующая лицензия (ФЗ «Об оружии»)',
          desc: 'При наличии лицензии на оружие ношение в кобуре/за спиной на предохранителе абсолютно законно. Запрещено только открытое ношение в руках!'
        });
        list.push({
          icon: '🔍',
          title: 'Незаконный первичный обыск',
          desc: 'Первичный обыск разрешен ТОЛЬКО после законного задержания с оглашением причины. Обыск «просто так» делает все улики недействительными!'
        });
      } else if (num === '64' || title.includes('наркотик')) {
        list.push({
          icon: '🧪',
          title: 'Требование химической экспертизы',
          desc: 'Визуально определить наркотики сотрудник не имеет права. Требуйте экспертизу в ЦГБ. Без заключения медиков обвинение не имеет силы!'
        });
      } else if (num === '79' || title.includes('взятк')) {
        list.push({
          icon: '💼',
          title: 'Провокация на взятку',
          desc: 'Если сотрудник сам намекал «договориться на месте» — это провокация взятки. Требуйте запись боди-камеры и вызов прокуратуры.'
        });
      }

      // Universal Criminal Defenses
      list.push({
        icon: '📢',
        title: 'Нарушение Миранды и прав задержанного',
        desc: 'Если сотрудник не зачитал Миранду, не дал 3 минуты на звонок или отказал в адвокате — задержание признается незаконным через прокуратуру/суд!'
      });

      list.push({
        icon: '📹',
        title: 'Откат боди-камеры сотрудника (72 часа)',
        desc: 'Сотрудник ОБЯЗАН хранить непрерывную видеозапись ситуации 72 часа. Если у него нет отката момента нарушения — вас обязаны освободить!'
      });

      if (item.stars > 0 && item.stars <= 3) {
        list.push({
          icon: '⚖️',
          title: 'Право на освобождение под залог (Ст. 33)',
          desc: 'Данная статья не является особо тяжкой. Адвокат имеет законное право внести залог и освободить вас из КПЗ без отсидки срока!'
        });
      }
    }

    // OOC Rules Defenses
    else if (docId.includes('rules')) {
      if (num === '4.10' || title.includes('death match') || title.includes('dm')) {
        list.push({
          icon: '🎯',
          title: 'Наличие 1 из 10 законных IC причин',
          desc: 'Стрельба разрешена: после 3 требований с оружием, при нанесении урона, угоне личного авто, проникновении на ВЧ/ФСИН, или отбитии союзника.'
        });
        list.push({
          icon: '🎬',
          title: 'Правило первого отката (п. 4.21)',
          desc: 'Случайный выстрел или удар без урона можно официально откатить в /b чат один раз без согласия второй стороны.'
        });
      } else if (num === '4.8' || title.includes('power gaming') || title.includes('pg')) {
        list.push({
          icon: '👥',
          title: 'Исключение для отбития союзников (п. 4.8)',
          desc: 'Правило 4.8 прямо гласит: разрешено отбивать членов своей или союзной фракции / семьи во время задержания БЕЗ численных ограничений!'
        });
      } else if (num === '4.9' || title.includes('revenge kill') || title.includes('rk')) {
        list.push({
          icon: '⏱️',
          title: 'Истечение 20 минут',
          desc: 'Запрет на возврат действует только 20 минут с момента смерти. По истечении 20 минут приезд на локацию не является нарушением RK.'
        });
      } else if (num === '4.12' || title.includes('drive') || title.includes('nrd')) {
        list.push({
          icon: '🚙',
          title: 'Список разрешенных внедорожников',
          desc: 'В правиле 4.12 указан официальный список из 213 внедорожников, которым РАЗРЕШЕНА езда по полям и бездорожью!'
        });
      } else {
        list.push({
          icon: '⚖️',
          title: 'Презумпция невиновности и откат',
          desc: 'Администрация выдает наказание только при наличии видеозаписи полного контекста ситуации (минимум за 30 секунд до инцидента).'
        });
      }
    }

    return list;
  }

  window.copyPartText = function (text) {
    navigator.clipboard.writeText(text).then(() => {
      showToast('Часть статьи скопирована в буфер!');
    });
  };

  // 💼 PERSONAL RP BINDER (ГДЕ НАСТРОЙКИ РЕАЛЬНО ПОМОГАЮТ!)
  function renderPersonalBinder() {
    if (!binderCardsGrid) return;
    binderCardsGrid.innerHTML = '';

    const prof = ORG_PROFILES[userSettings.org] || ORG_PROFILES.gibdd;
    const name = userSettings.officerName || 'Алексей Смирнов';
    const staticId = userSettings.officerStatic || '41255';
    const rank = userSettings.officerRank || prof.defaultRank;
    const role = userSettings.officerRole || prof.defaultRole;
    const org = prof.name;

    const cards = [];

    if (userSettings.org === 'army') {
      // ВОИНСКАЯ ЧАСТЬ №12132 (АРМИЯ / ВС РФ)
      cards.push({
        title: '🪖 Воинское приветствие и доклад о прибытии',
        desc: 'Строевой устав ч. 27-29: подход к начальнику и доклад',
        text: `/me принял строевую стойку и приложил правую руку к головному убору\n"Товарищ Командир, ${rank} ${name} (статик #${staticId}) по вашему приказу прибыл!"`
      });

      cards.push({
        title: '🚶 Доклад дежурного / дневального по посту',
        desc: 'Устав КПС ч. 3.6 - 3.16: доклад по форме',
        text: `"Здравия желаю, товарищ Командир! За время моего дежурства на посту происшествий не случилось. Дневальный ${rank} ${name}, статик #${staticId}!"`
      });

      cards.push({
        title: '🛑 Предупреждение на КПП / ЗОТ части (Устав КПС ч. 3.10)',
        desc: 'Законное требование постового перед открытием огня',
        text: `"Стой, стрелять буду! Вы находитесь в охраняемой зоне Воинской части №12132! Немедленно покиньте территорию за линию контрольно-пропускного пункта, считаю до трёх, иначе открываю огонь на поражение!"`
      });

      cards.push({
        title: '🎖️ Ответ на благодарность командования (Строевой устав ч. 30)',
        desc: 'Отдача воинского приветствия при благодарности лично бойцу',
        text: `/me выполнил воинское приветствие\n"Служу России!"`
      });

      cards.push({
        title: '📢 Доклад в рацию о нападении на военный объект / КПП',
        desc: 'Устав КПС ч. 3.11.2: тревога в рацию при нападении',
        text: `/r [РОиО/ВЧ] Докладывает ${rank} ${name}. Внимание всем постам! Нападение на территорию Воинской части №12132! Занять круговую оборону!`
      });

      cards.push({
        title: '🔍 Досмотр транспорта на КПП части',
        desc: 'Устав КПС ч. 3.10.3: проверка служебного/гражданского авто',
        text: `/do В руках находится служебный досмотровый фонарь.\n/me проверил багажное отделение и салон автомобиля на предмет запрещенных предметов и несанкционированного провоза лиц`
      });
    } else if (prof.isState) {
      // 1. Показать удостоверение в чат (/me /do)
      cards.push({
        title: '🪪 Показать удостоверение в чат',
        desc: 'Официальная РП отыгровка удостоверения со всеми вашими данными',
        text: `/do В нагрудном кармане форменной куртки находится служебное удостоверение.\n/me достал удостоверение сотрудника ${org} на имя ${rank} ${name} (должность: ${role}, жетон: #${staticId}) и предъявил гражданину в развернутом виде\n/do В удостоверении указаны действующие реквизиты сотрудника ${org}.`
      });

      // 2. Голосовое представление
      cards.push({
        title: '📢 Голосовое представление',
        desc: 'Текст для речи в голосовой чат при остановке или проверке документов',
        text: `"Здравия желаю! ${role} ${org}, ${rank} ${name}, жетон #${staticId}. Назовите причину нахождения здесь и предъявите ваши документы."`
      });

      // 3. Зачитать правило Миранды от своего имени
      cards.push({
        title: '📜 Зачитать Миранду от своего имени',
        desc: 'Отыгровка жетона и прав задержанного по Процессуальному Кодексу',
        text: `/me указал на свой нагрудный жетон #${staticId}\n/do В кармане находится памятка процессуальных прав задержанного.\n/me достал памятку и чётко зачитал гражданину правило Миранды:\n"Вы имеете право хранить молчание. Всё, что вы скажете, может и будет использовано против вас. Вы имеете право на один телефонный звонок (до 3 минут) и на адвоката. Вы понимаете свои права?"`
      });

      // 4. Требование об остановке в мегафон
      cards.push({
        title: '🛑 Мегафон: Требование об остановке т/с',
        desc: 'Законное требование сотрудника при погоне',
        text: `/m [${org}] Водитель транспортного средства! Прижмитесь к обочине и заглушите двигатель!\n/m В случае неповиновения законному требованию сотрудника ${org} будет открыт огонь по колесам!`
      });

      // 5. Первичный обыск задержанного
      cards.push({
        title: '🔍 Первичный обыск задержанного',
        desc: 'Отыгровка обыска на оружие согласно ПК РФ',
        text: `/do На поясе сотрудника ${rank} ${name} закреплена пара одноразовых перчаток.\n/me надел резиновые перчатки и провел руками по поясу и одежде задержанного\n/me прощупал карманы и скрытые элементы одежды на предмет огнестрельного оружия`
      });

      // 6. Посадка в КПЗ
      cards.push({
        title: '⛓️ Посадка в КПЗ / Передача дежурному',
        desc: 'Финальный этап ареста с оформлением личного дела',
        text: `/do На рабочем столе находится бланк протокола ареста.\n/me заполнил протокол ареста: оформил ${rank} ${name} (#${staticId}), передал копию дежурному\n/me открыл решетку камеры предварительного заключения и завел задержанного внутрь`
      });
    } else {
      // КРАЙМ ОТЫГРОВКИ
      // 1. Ограбление жертвы
      cards.push({
        title: '💰 Ограбление жертвы',
        desc: 'Отыгровка грабежа по правилам сервера с оружием',
        text: `/do На лице персонажа надета криминальная маска.\n"Руки за голову, без резких движений! Это ограбление, при сопротивлении открываем огонь!"\n/me убрал оружие за спину, подошел к жертве и быстро проверил карманы\n/do В карманах обнаружен бумажник с наличными средствами.\n/me достал купюры и убрал к себе в карман`
      });

      // 2. Связывание и мешок
      cards.push({
        title: '🪢 Связывание и мешок на голову',
        desc: 'Отыгровка похищения или захвата заложника',
        text: `/do В рюкзаке лежат крепкие пластиковые стяжки и плотный тканевый мешок.\n/me завел руки человека за спину и плотно затянул пластиковые стяжки на запястьях\n/me натянул тканевый мешок на голову человека, ограничив ему обзор`
      });

      // 3. Посадка заложника в багажник
      cards.push({
        title: '🚗 Посадка в багажник / салон',
        desc: 'Транспортировка похищенного',
        text: `/me открыл крышку багажника автомобиля\n/me пригнул голову связанного человека и аккуратно поместил его в багажное отделение\n/me захлопнул крышку багажника и заблокировал замки`
      });

      // 4. Отбитие своего союзника
      cards.push({
        title: '⚔️ Отбитие союзника (Исключение PG п. 4.8)',
        desc: 'Законное требование к госникам отпустить союзника',
        text: `"Оружие на землю и отошли от нашего человека на пять шагов! Считаю до пяти, иначе открываем огонь на поражение!"`
      });
    }

    cards.forEach(c => {
      const cardEl = document.createElement('div');
      cardEl.className = 'binder-card';
      cardEl.innerHTML = `
        <div class="binder-card-title">
          <span>${c.title}</span>
          <button class="btn-inspector-action primary-btn" style="padding: 3px 8px; font-size: 11px;" onclick="copyBinderText(${JSON.stringify(c.text)})">
            📋 Скопировать
          </button>
        </div>
        <div style="font-size: 11.5px; color: var(--text-dim);">${escapeHtml(c.desc)}</div>
        <div class="binder-text-preview">${escapeHtml(c.text)}</div>
      `;
      binderCardsGrid.appendChild(cardEl);
    });
  }

  window.copyBinderText = function (text) {
    navigator.clipboard.writeText(text).then(() => {
      showToast('РП-отыгровка скопирована! Вставляйте в чат игры (Ctrl+V)');
    });
  };

  window.copyMyCredentials = function () {
    const prof = ORG_PROFILES[userSettings.org] || ORG_PROFILES.gibdd;
    const name = userSettings.officerName || 'Имя не указано';
    const rank = userSettings.officerRank || prof.defaultRank;
    const role = userSettings.officerRole || prof.defaultRole;
    const staticId = userSettings.officerStatic || '---';

    const creds = `${rank} ${name}, ${role} ${prof.name} (статик: #${staticId})`;
    navigator.clipboard.writeText(creds).then(() => {
      showToast('Ваши служебные данные скопированы в буфер!');
    });
  };

  // Add Part directly from Article Card to Calculator
  window.addPartToCalcFromCard = function (artId, partNum) {
    const partNumStr = String(partNum).trim();

    // 1. Check in UK_PENAL_TITLES catalog
    if (UK_PENAL_TITLES[partNumStr]) {
      const info = UK_PENAL_TITLES[partNumStr];
      const partObj = {
        id: 'uk_catalog_' + partNumStr.replace('.', '_'),
        artNum: partNumStr.split('.')[0],
        partNum: partNumStr,
        title: info.title,
        years: info.years,
        stars: info.stars,
        fine: info.fine || 0
      };
      if (!state.calcList.some(x => x.partNum === partNumStr)) {
        state.calcList.push(partObj);
        renderCalculator();
        showToast(`✓ Ст. ${partNumStr} добавлена в протокол ареста!`);
      } else {
        showToast(`Ст. ${partNumStr} уже есть в протоколе`);
      }
      return;
    }

    // 2. Check in calcPartsCatalog
    let partObj = calcPartsCatalog.find(p => p.id === artId || p.partNum === partNumStr);
    if (!partObj) {
      const art = RMRP_DATA.articles.find(a => a.id === artId || a.num === partNumStr);
      if (art) {
        const sanction = parsePartSanction(art.text, art.stars);
        partObj = {
          id: art.id,
          artNum: art.num,
          partNum: art.num,
          title: art.title.replace(/^(?:Статья|Пункт)?\s*[0-9]+(?:\.[0-9]+)*[\.:\s—-]+/i, '').trim(),
          years: sanction.years || art.stars || 1,
          stars: sanction.stars || art.stars || 1,
          fine: sanction.fine || 0
        };
      }
    }

    if (partObj && !state.calcList.some(x => x.partNum === partObj.partNum)) {
      state.calcList.push(partObj);
      renderCalculator();
      showToast(`✓ Ст. ${partObj.partNum} добавлена в протокол ареста!`);
    } else if (partObj) {
      showToast(`Ст. ${partObj.partNum} уже добавлена в калькулятор`);
    }
  };

  // Calculator with Complete Term Summation according to Art. 30.2 UK RF
  function renderCalculator() {
    if (!desktopCalcList) return;
    desktopCalcList.innerHTML = '';

    if (state.calcList.length === 0) {
      desktopCalcList.innerHTML = `<div style="color: var(--text-dim); font-size: 12px; padding: 6px;">Выберите статьи или части УК РФ из списка выше.</div>`;
      if (desktopCalcYears) desktopCalcYears.textContent = '0 лет';
      if (desktopCalcMinutes) desktopCalcMinutes.textContent = '0 минут';
      if (desktopCalcStars) desktopCalcStars.textContent = '0 ★';
      if (desktopCalcFine) desktopCalcFine.textContent = '0 ₽';
      if (desktopCalcBail) {
        desktopCalcBail.textContent = 'Разрешен';
        desktopCalcBail.style.color = '#38bdf8';
      }
      if (desktopCalcOutput) desktopCalcOutput.value = '';
      return;
    }

    let yearsSum = 0;
    let starsSum = 0;
    let fineSum = 0;
    let hasFelony = false;

    state.calcList.forEach((a, i) => {
      const pYears = a.years || a.stars || 1;
      const pStars = a.stars || 1;
      const pFine = a.fine || 0;

      yearsSum += pYears;
      starsSum += pStars;
      fineSum += pFine;

      if (pStars >= 4 || pYears >= 6 || /убийство|теракт|побег|похищение|взятка/i.test(a.title)) {
        hasFelony = true;
      }

      const row = document.createElement('div');
      row.style.display = 'flex';
      row.style.justifyContent = 'space-between';
      row.style.alignItems = 'center';
      row.style.background = 'rgba(0,0,0,0.3)';
      row.style.padding = '7px 12px';
      row.style.borderRadius = '6px';
      row.style.fontSize = '12.5px';

      const fineTag = pFine > 0 ? ` • Штраф: ${pFine.toLocaleString('ru-RU')}₽` : '';

      row.innerHTML = `
        <div>
          <strong>Ст. ${escapeHtml(a.partNum || a.num)} — ${escapeHtml(a.title)}</strong>
          <span style="color: #38bdf8; margin-left: 8px;">${pYears} лет (${pYears * 10} мин КПЗ)</span>
          <span style="color: var(--accent-amber); margin-left: 6px;">${'★'.repeat(Math.min(5, pStars))}</span>
          <span style="color: #fca5a5; font-size: 11.5px;">${fineTag}</span>
        </div>
        <button class="btn-inspector-action" style="padding: 2px 7px; color: var(--accent-red);" onclick="removeDesktopCalcItem(${i})">✕</button>
      `;
      desktopCalcList.appendChild(row);
    });

    // Art. 30.2 UK RF: Max prison term upon summation is 15 years (150 minutes)
    const cappedYears = Math.min(15, yearsSum);
    const timeMinutes = cappedYears * 10;
    const cappedStars = Math.min(5, starsSum);

    if (desktopCalcYears) {
      desktopCalcYears.textContent = `${cappedYears} лет ${yearsSum > 15 ? '(макс. предел 15 лет)' : ''}`;
    }
    if (desktopCalcMinutes) {
      const hours = Math.floor(timeMinutes / 60);
      const mins = timeMinutes % 60;
      const hoursStr = hours > 0 ? ` (${hours} ч ${mins} мин)` : '';
      desktopCalcMinutes.textContent = `${timeMinutes} минут${hoursStr}`;
    }
    if (desktopCalcStars) {
      desktopCalcStars.textContent = `${cappedStars} ★ (суммарно ${starsSum}★)`;
    }
    if (desktopCalcFine) {
      desktopCalcFine.textContent = fineSum > 0 ? `${fineSum.toLocaleString('ru-RU')} ₽` : '0 ₽';
    }

    if (desktopCalcBail) {
      if (hasFelony || cappedStars >= 4 || cappedYears >= 6) {
        desktopCalcBail.textContent = 'Запрещен (Тяжкая статья)';
        desktopCalcBail.style.color = 'var(--accent-red)';
      } else {
        desktopCalcBail.textContent = 'Разрешен';
        desktopCalcBail.style.color = 'var(--accent-green)';
      }
    }

    // Separate officer static, rank, role, name from userSettings
    const suspect = (desktopCalcSuspect.value || '').trim() || '[Имя Фамилия задержанного]';
    const suspectStatic = (desktopCalcSuspectStatic.value || '').trim();
    const suspectLine = suspectStatic ? `${suspect} (Статик: #${suspectStatic})` : suspect;

    const prof = ORG_PROFILES[userSettings.org] || ORG_PROFILES.gibdd;
    const officerName = userSettings.officerName || 'Алексей Смирнов';
    const officerRank = userSettings.officerRank || prof.defaultRank;
    const officerRole = userSettings.officerRole || prof.defaultRole;
    const officerStatic = userSettings.officerStatic ? `(Статик: #${userSettings.officerStatic})` : '';

    const articlesStr = state.calcList.map(a => {
      const y = a.years || a.stars || 1;
      const st = a.stars || 1;
      const f = a.fine > 0 ? `, штраф ${a.fine.toLocaleString('ru-RU')}₽` : '';
      return `• Ст. ${a.partNum || a.num} УК РФ — ${a.title} (${y} лет лишения свободы, ${st}★${f})`;
    }).join('\n');

    desktopCalcOutput.value = `ПРОТОКОЛ ЗАДЕРЖАНИЯ / АРЕСТА
Оформляющий сотрудник: ${officerRank} ${officerName} ${officerStatic}
Должность: ${officerRole}, ${prof.name}
Задержанный: ${suspectLine}

Инкриминируемые статьи УК РФ:
${articlesStr}

Назначение наказания по совокупности преступлений (Ст. 30.2 УК РФ):
- Суммарный срок лишения свободы: ${cappedYears} лет ${yearsSum > 15 ? '(максимальный предел сложения 15 лет)' : '(сроки за каждое преступление суммированы)'}
- Время заключения в КПЗ / ФСИН: ${timeMinutes} минут
- Уровень розыска по СПРП: ${cappedStars} ★
${fineSum > 0 ? `- Наложенный штраф: ${fineSum.toLocaleString('ru-RU')} ₽\n` : ''}- Право на освобождение под залог: ${hasFelony || cappedStars >= 4 ? 'Запрещен (тяжкая статья)' : 'Разрешен'}
Время составления протокола: ${new Date().toLocaleTimeString('ru-RU')}`;
  }

  window.removeDesktopCalcItem = function (i) {
    state.calcList.splice(i, 1);
    renderCalculator();
  };

  window.copyDesktopProtocol = function () {
    const val = desktopCalcOutput.value;
    if (!val) return;
    navigator.clipboard.writeText(val).then(() => showToast('Протокол ареста скопирован в буфер!'));
  };

  window.resetDesktopCalc = function () {
    state.calcList = [];
    desktopCalcSuspect.value = '';
    desktopCalcSuspectStatic.value = '';
    renderCalculator();
    showToast('Калькулятор очищен');
  };

  // Save Settings with Separate Static, Rank, Role
  window.saveDesktopSettings = function () {
    userSettings.org = desktopSettingsOrg.value;
    userSettings.officerName = desktopSettingsName.value.trim();
    userSettings.officerStatic = desktopSettingsStatic.value.trim();
    userSettings.officerRank = desktopSettingsRank.value.trim();
    userSettings.officerRole = desktopSettingsRole.value.trim();
    userSettings.hotkey = desktopSettingsHotkey.value;
    userSettings.defaultShort = desktopSettingsDefaultShort ? desktopSettingsDefaultShort.checked : false;

    localStorage.setItem('rmrp_user_settings_v4', JSON.stringify(userSettings));

    applyProfile(userSettings.org);
    showToast(`Настройки сохранены! Орг: ${ORG_PROFILES[userSettings.org]?.name}, Звание: ${userSettings.officerRank}, Клавиша: ${userSettings.hotkey}`);

    setTimeout(() => {
      switchNav('all');
    }, 600);
  };

  // Copy Actions
  window.copyCurrentShort = function () {
    const art = state.selectedArticle;
    if (!art) return;
    const titleFormatted = getFullFormattedTitle(art);
    const ref = `${art.docShort || art.docTitle}, ${titleFormatted} ${art.stars > 0 ? '(' + art.stars + '★)' : ''} ${art.punishment ? '[' + art.punishment + ']' : ''}`.trim();
    navigator.clipboard.writeText(ref).then(() => {
      showToast('Статья скопирована для рапорта!');
    });
  };

  window.copyCurrentFull = function () {
    const art = state.selectedArticle;
    if (!art) return;
    const titleFormatted = getFullFormattedTitle(art);
    const full = `${art.docTitle}\n${art.chapter ? art.chapter + '\n' : ''}${titleFormatted}\n\n${art.text}\n\nНаказание: ${art.punishment || 'Не указано'}`;
    navigator.clipboard.writeText(full).then(() => {
      showToast('Полный текст статьи скопирован в буфер!');
    });
  };

  window.toggleCurrentBookmark = function () {
    const art = state.selectedArticle;
    if (!art) return;
    if (state.bookmarks.has(art.id)) {
      state.bookmarks.delete(art.id);
      showToast('Удалено из избранного');
    } else {
      state.bookmarks.add(art.id);
      showToast('Добавлено в избранное ⭐');
    }
    localStorage.setItem('rmrp_favs', JSON.stringify(Array.from(state.bookmarks)));
    updateCounters();
    renderInspector();
  };

  window.openCurrentForum = function () {
    const art = state.selectedArticle;
    if (!art) return;
    const doc = RMRP_DATA.documents.find(d => d.id === art.docId);
    const url = doc ? doc.url : 'https://forum.rmrp.ru';
    window.open(url, '_blank');
  };

  // State Helpers
  window.copyMirandaText = function () {
    const text = document.getElementById('stateMirandaQuote').innerText.trim();
    navigator.clipboard.writeText(text).then(() => showToast('Текст Миранды скопирован!'));
  };

  window.copyMirandaRP = function () {
    const text = document.getElementById('stateMirandaQuote').innerText.trim();
    const full = `/me показал гражданину нагрудный жетон #${userSettings.officerStatic || '---'}\n/do В кармане сотрудника находится памятка с правами задержанного.\n/me достал памятку и зачитал гражданину правило Миранды:\n"${text}"`;
    navigator.clipboard.writeText(full).then(() => showToast('Отыгровка Миранды скопирована для чата!'));
  };

  function highlightTerms(text, query) {
    if (!query || !text) return escapeHtml(text);
    let terms = [query.trim()];
    if (SYNONYMS[query.trim().toLowerCase()]) {
      terms = terms.concat(SYNONYMS[query.trim().toLowerCase()]);
    }
    terms = terms.filter(t => t.length > 1);
    if (terms.length === 0) return escapeHtml(text);

    const pattern = terms.map(t => escapeRegExp(t)).join('|');
    const regex = new RegExp('(' + pattern + ')', 'gi');
    return text.split(regex).map(p => {
      if (regex.test(p)) return `<mark class="search-highlight">${escapeHtml(p)}</mark>`;
      return escapeHtml(p);
    }).join('');
  }

  function escapeHtml(s) {
    if (!s) return '';
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  function escapeRegExp(s) {
    return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  }

  function showToast(msg) {
    desktopToast.innerHTML = `<span>✓</span> <span>${escapeHtml(msg)}</span>`;
    desktopToast.style.display = 'flex';
    clearTimeout(desktopToast._timer);
    desktopToast._timer = setTimeout(() => {
      desktopToast.style.display = 'none';
    }, 2400);
  }

  // Mini Overlay Mode Toggle
  window.toggleMiniMode = function () {
    const isMini = document.body.classList.toggle('mini-mode');
    const miniIcon = document.getElementById('miniModeIcon');
    const miniText = document.getElementById('miniModeText');
    if (miniIcon) miniIcon.textContent = isMini ? '🗖' : '🗗';
    if (miniText) miniText.textContent = isMini ? 'Полный' : 'Мини-режим';
    showToast(isMini ? '🗗 Включен компактный оверлей для игры' : '🗖 Полный рабочий режим');
    updateWindowTitle();
  };

  // Native Window Actions (─, ✕)
  window.windowAction = function (act) {
    if (act === 'minimize') {
      document.title = document.title + ' [ACT:MIN]';
      setTimeout(updateWindowTitle, 350);
    } else if (act === 'close') {
      document.title = document.title + ' [ACT:CLOSE]';
      setTimeout(updateWindowTitle, 350);
    }
  };

  // Disable Browser Context Menu for Native Desktop App Feel
  window.addEventListener('contextmenu', (e) => {
    if (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA') return;
    e.preventDefault();
  });

  document.addEventListener('DOMContentLoaded', init);
  if (document.readyState === 'complete' || document.readyState === 'interactive') init();

})();
