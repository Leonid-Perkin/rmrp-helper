//! Source data from app.js. Defaults are suggestions, never applied to a character.
use crate::{CharacterProfile, ProfileField, Template, TemplatePart};

/// The separate credentials action from app.js, without its fallback values.
pub fn credentials_template() -> Template {
    use ProfileField::*;
    use TemplatePart::*;
    Template {
        parts: vec![
            Field(Rank),
            Text(" ".into()),
            Field(Name),
            Text(", ".into()),
            Field(Role),
            Text(" ".into()),
            Field(Organization),
            Text(" (статик: #".into()),
            Field(StaticId),
            Text(")".into()),
        ],
    }
}

/// The separate Miranda action takes the quote from the caller (the original reads
/// it from the DOM). The quote is inserted as text, never parsed as a template.
pub fn miranda_template(quote: &str) -> Template {
    use TemplatePart::*;
    Template { parts: vec![
        Text("/me показал гражданину нагрудный жетон #".into()),
        Field(ProfileField::StaticId),
        Text(format!("\n/do В кармане сотрудника находится памятка с правами задержанного.\n/me достал памятку и зачитал гражданину правило Миранды:\n\"{}\"", quote.trim())),
    ] }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchChip {
    pub label: &'static str,
    pub query: &'static str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrganizationProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub badge: &'static str,
    pub icon: &'static str,
    pub is_state: bool,
    pub default_rank: &'static str,
    pub default_role: &'static str,
    pub chips: &'static [SearchChip],
}

pub static ORGANIZATIONS: &[OrganizationProfile] = &[
    OrganizationProfile {
        id: "gibdd",
        name: "ГИБДД / ДПС",
        badge: "🚓 ГИБДД / ДПС",
        icon: "🚓",
        is_state: true,
        default_rank: "Лейтенант",
        default_role: "Инспектор ОБ ДПС",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "КоАП РФ",
                query: "КоАП РФ",
            },
            SearchChip {
                label: "ПДД",
                query: "ПДД",
            },
            SearchChip {
                label: "ФЗ о полиции",
                query: "ФЗ «О полиции»",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
            SearchChip {
                label: "Оружие (63)",
                query: "63",
            },
            SearchChip {
                label: "Убийство (37)",
                query: "37",
            },
            SearchChip {
                label: "Угон (49)",
                query: "49",
            },
            SearchChip {
                label: "Взятка (79)",
                query: "79",
            },
            SearchChip {
                label: "Неподчинение",
                query: "Неподчинение",
            },
        ],
    },
    OrganizationProfile {
        id: "mvd",
        name: "МВД / ГУВД (Полиция)",
        badge: "👮 МВД / ГУВД",
        icon: "👮",
        is_state: true,
        default_rank: "Капитан",
        default_role: "Оперуполномоченный УГРО",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "КоАП РФ",
                query: "КоАП РФ",
            },
            SearchChip {
                label: "ФЗ о полиции",
                query: "ФЗ «О полиции»",
            },
            SearchChip {
                label: "ПК РФ",
                query: "ПК РФ",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
            SearchChip {
                label: "Убийство (37)",
                query: "37",
            },
            SearchChip {
                label: "Оружие (63)",
                query: "63",
            },
            SearchChip {
                label: "Наркотики (64)",
                query: "64",
            },
            SearchChip {
                label: "Взятка (79)",
                query: "79",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
        ],
    },
    OrganizationProfile {
        id: "fsb",
        name: "ФСБ",
        badge: "🕵️ ФСБ",
        icon: "🕵️",
        is_state: true,
        default_rank: "Майор ФСБ",
        default_role: "Спецагент ЦСН",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "ФЗ о ФСБ",
                query: "ФЗ «О Федеральной службе безопасности»",
            },
            SearchChip {
                label: "Гостайна",
                query: "государственной тайне",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
            SearchChip {
                label: "Теракт (53)",
                query: "53",
            },
            SearchChip {
                label: "Госизмена (69)",
                query: "69",
            },
            SearchChip {
                label: "Взятка (79)",
                query: "79",
            },
            SearchChip {
                label: "Оружие (63)",
                query: "63",
            },
        ],
    },
    OrganizationProfile {
        id: "rosgvard",
        name: "Росгвардия (ВНГ)",
        badge: "🛡️ Росгвардия",
        icon: "🛡️",
        is_state: true,
        default_rank: "Прапорщик",
        default_role: "Боец ОМОН / СОБР",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "ФЗ о Росгвардии",
                query: "ФЗ «О Росгвардии»",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
            SearchChip {
                label: "Оружие (63)",
                query: "63",
            },
            SearchChip {
                label: "Беспорядки (60)",
                query: "60",
            },
            SearchChip {
                label: "Нападение на тюрьму",
                query: "тюрьмы",
            },
            SearchChip {
                label: "Поставки",
                query: "поставок",
            },
        ],
    },
    OrganizationProfile {
        id: "fsin",
        name: "ФСИН",
        badge: "⛓️ ФСИН",
        icon: "⛓️",
        is_state: true,
        default_rank: "Капитан внутренней службы",
        default_role: "Инспектор режима и охраны",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "66-ФЗ ФСИН",
                query: "ФСИН",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
            SearchChip {
                label: "Побег (87)",
                query: "87",
            },
            SearchChip {
                label: "Нападение на тюрьму",
                query: "тюрьмы",
            },
            SearchChip {
                label: "Оружие (63)",
                query: "63",
            },
        ],
    },
    OrganizationProfile {
        id: "prok",
        name: "Прокуратура / Суд / СК",
        badge: "⚖️ Прокуратура/Суд",
        icon: "⚖️",
        is_state: true,
        default_rank: "Юрист 1 класса",
        default_role: "Следователь СК РФ",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "УПК РФ",
                query: "УПК РФ",
            },
            SearchChip {
                label: "ПК РФ",
                query: "ПК РФ",
            },
            SearchChip {
                label: "ФЗ о прокуратуре",
                query: "прокуратуре",
            },
            SearchChip {
                label: "Превышение (77)",
                query: "77",
            },
            SearchChip {
                label: "Халатность (80)",
                query: "80",
            },
            SearchChip {
                label: "Взятка (79)",
                query: "79",
            },
        ],
    },
    OrganizationProfile {
        id: "gov",
        name: "Правительство / Мэрия",
        badge: "🏛️ Правительство",
        icon: "🏛️",
        is_state: true,
        default_rank: "Советник",
        default_role: "Служащий Аппарата Правительства",
        chips: &[
            SearchChip {
                label: "Конституция",
                query: "Конституция",
            },
            SearchChip {
                label: "ФКЗ о Правительстве",
                query: "Правительстве",
            },
            SearchChip {
                label: "ФЗ о Госслужбе",
                query: "государственной службе",
            },
            SearchChip {
                label: "ЗОТ",
                query: "ЗОТ",
            },
        ],
    },
    OrganizationProfile {
        id: "army",
        name: "Армия (ВС РФ, ВЧ №12132)",
        badge: "🎖️ Армия (ВЧ №12132)",
        icon: "🎖️",
        is_state: true,
        default_rank: "Сержант",
        default_role: "Командир отделения охраны РОиО",
        chips: &[
            SearchChip {
                label: "🎖️ Уставы ВЧ",
                query: "ВЧ",
            },
            SearchChip {
                label: "Внутренний устав",
                query: "Внутренний устав",
            },
            SearchChip {
                label: "Строевой устав",
                query: "Строевой устав",
            },
            SearchChip {
                label: "Устав КПС (Караулы)",
                query: "Устав КПС",
            },
            SearchChip {
                label: "КПП-1 и КПП-2",
                query: "КПП",
            },
            SearchChip {
                label: "Пост Склад",
                query: "Главный Склад",
            },
            SearchChip {
                label: "Применение оружия",
                query: "оружия",
            },
            SearchChip {
                label: "Субординация",
                query: "Субординация",
            },
            SearchChip {
                label: "Строевая стойка",
                query: "Строевая стойка",
            },
            SearchChip {
                label: "ЗОТ (Воинская часть)",
                query: "ЗОТ",
            },
            SearchChip {
                label: "УК РФ (Проникновение 62.3)",
                query: "62.3",
            },
            SearchChip {
                label: "Поставки вооружения",
                query: "поставок",
            },
        ],
    },
    OrganizationProfile {
        id: "cgb",
        name: "ЦГБ (Больница / Медики)",
        badge: "🏥 ЦГБ",
        icon: "🏥",
        is_state: true,
        default_rank: "Врач-хирург",
        default_role: "Сотрудник скорой помощи",
        chips: &[
            SearchChip {
                label: "29-ФЗ Здравоохранение",
                query: "охране здоровья",
            },
            SearchChip {
                label: "Правила ЦГБ (п. 5.13)",
                query: "5.13",
            },
            SearchChip {
                label: "PG медика (п. 4.8.2)",
                query: "4.8.2",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
            SearchChip {
                label: "ЗЗ",
                query: "ЗЗ",
            },
        ],
    },
    OrganizationProfile {
        id: "codd",
        name: "ЦОДД",
        badge: "🚗 ЦОДД",
        icon: "🚗",
        is_state: true,
        default_rank: "Старший инспектор",
        default_role: "Патруль ЦОДД",
        chips: &[
            SearchChip {
                label: "ПДД",
                query: "ПДД",
            },
            SearchChip {
                label: "ФЗ об ОДД",
                query: "организации дорожного",
            },
            SearchChip {
                label: "Правила ЦОДД (п. 5.14)",
                query: "5.14",
            },
        ],
    },
    OrganizationProfile {
        id: "advokat",
        name: "Адвокатура",
        badge: "💼 Адвокат",
        icon: "💼",
        is_state: true,
        default_rank: "Адвокат Палаты",
        default_role: "Защитник по уголовным делам",
        chips: &[
            SearchChip {
                label: "50-ФЗ Адвокатура",
                query: "адвокатской деятельности",
            },
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "ПК РФ",
                query: "ПК РФ",
            },
            SearchChip {
                label: "Залог (Ст. 33)",
                query: "33",
            },
            SearchChip {
                label: "Смягчающие (Ст. 27)",
                query: "27",
            },
            SearchChip {
                label: "Права задержанного",
                query: "Миранда",
            },
        ],
    },
    OrganizationProfile {
        id: "crime",
        name: "ОПГ / Мафия / Картель",
        badge: "💀 Крайм / ОПГ",
        icon: "💀",
        is_state: false,
        default_rank: "Авторитет",
        default_role: "Член группировки",
        chips: &[
            SearchChip {
                label: "Ограбления игроков",
                query: "Ограбления игроков",
            },
            SearchChip {
                label: "Похищения игроков",
                query: "Похищения игроков",
            },
            SearchChip {
                label: "Война за КрАЗ",
                query: "КрАЗ",
            },
            SearchChip {
                label: "Налеты",
                query: "налетов",
            },
            SearchChip {
                label: "Зеленые зоны (ЗЗ)",
                query: "ЗЗ",
            },
            SearchChip {
                label: "Маски (п. 5.12)",
                query: "5.12",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
            SearchChip {
                label: "PG",
                query: "PG",
            },
            SearchChip {
                label: "Слив склада",
                query: "4.20",
            },
        ],
    },
    OrganizationProfile {
        id: "family",
        name: "Крайм Семья",
        badge: "👥 Крайм Семья",
        icon: "👥",
        is_state: false,
        default_rank: "Старший состава",
        default_role: "Боец семьи",
        chips: &[
            SearchChip {
                label: "Правила семей",
                query: "семей",
            },
            SearchChip {
                label: "Союзы",
                query: "союзов",
            },
            SearchChip {
                label: "Ограбления игроков",
                query: "Ограбления игроков",
            },
            SearchChip {
                label: "Похищения",
                query: "похищений",
            },
            SearchChip {
                label: "Война за КрАЗ",
                query: "КрАЗ",
            },
            SearchChip {
                label: "Слив склада",
                query: "4.20",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
            SearchChip {
                label: "PG",
                query: "PG",
            },
        ],
    },
    OrganizationProfile {
        id: "trucker",
        name: "Дальнобойщики / Инкассация",
        badge: "📦 Дальнобой / Инкас",
        icon: "📦",
        is_state: false,
        default_rank: "Специалист",
        default_role: "Водитель-инкассатор",
        chips: &[
            SearchChip {
                label: "ПДД",
                query: "ПДД",
            },
            SearchChip {
                label: "Ограбления дальнобоя",
                query: "дальнобой",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
            SearchChip {
                label: "DB",
                query: "DB",
            },
            SearchChip {
                label: "ЗЗ",
                query: "ЗЗ",
            },
        ],
    },
    OrganizationProfile {
        id: "civil",
        name: "Гражданский",
        badge: "🚶 Гражданский",
        icon: "🚶",
        is_state: false,
        default_rank: "Гражданин",
        default_role: "Житель Москвы",
        chips: &[
            SearchChip {
                label: "УК РФ",
                query: "УК РФ",
            },
            SearchChip {
                label: "КоАП РФ",
                query: "КоАП РФ",
            },
            SearchChip {
                label: "ПДД",
                query: "ПДД",
            },
            SearchChip {
                label: "Общие правила",
                query: "Общие правила",
            },
            SearchChip {
                label: "DM",
                query: "DM",
            },
            SearchChip {
                label: "PG",
                query: "PG",
            },
            SearchChip {
                label: "Зеленые зоны",
                query: "ЗЗ",
            },
        ],
    },
];
/// Unknown IDs are not silently mapped to another organization.
pub fn organization(id: &str) -> Option<&'static OrganizationProfile> {
    ORGANIZATIONS.iter().find(|p| p.id == id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpCard {
    pub title: &'static str,
    pub description: &'static str,
    pub template: Template,
}
impl RpCard {
    pub fn render(&self, profile: &CharacterProfile) -> Result<String, Vec<crate::MissingField>> {
        self.template.render(profile)
    }
}

/// Selects the same binder branch as app.js. Rendering always uses the supplied character;
/// organization defaults, placeholder names and IDs are never silently substituted.
pub fn rp_cards(org: &OrganizationProfile) -> Vec<RpCard> {
    let group = if org.id == "army" {
        0
    } else if org.is_state {
        1
    } else {
        2
    };
    match group {
0 => vec![
 RpCard { title: "🪖 Воинское приветствие и доклад о прибытии", description: "Строевой устав ч. 27-29: подход к начальнику и доклад", template: Template { parts: vec![TemplatePart::Text("/me принял строевую стойку и приложил правую руку к головному убору\n\"Товарищ Командир, ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(" (статик #".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text(") по вашему приказу прибыл!\"".into()),] } },
 RpCard { title: "🚶 Доклад дежурного / дневального по посту", description: "Устав КПС ч. 3.6 - 3.16: доклад по форме", template: Template { parts: vec![TemplatePart::Text("\"Здравия желаю, товарищ Командир! За время моего дежурства на посту происшествий не случилось. Дневальный ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(", статик #".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text("!\"".into()),] } },
 RpCard { title: "🛑 Предупреждение на КПП / ЗОТ части (Устав КПС ч. 3.10)", description: "Законное требование постового перед открытием огня", template: Template { parts: vec![TemplatePart::Text("\"Стой, стрелять буду! Вы находитесь в охраняемой зоне Воинской части №12132! Немедленно покиньте территорию за линию контрольно-пропускного пункта, считаю до трёх, иначе открываю огонь на поражение!\"".into()),] } },
 RpCard { title: "🎖️ Ответ на благодарность командования (Строевой устав ч. 30)", description: "Отдача воинского приветствия при благодарности лично бойцу", template: Template { parts: vec![TemplatePart::Text("/me выполнил воинское приветствие\n\"Служу России!\"".into()),] } },
 RpCard { title: "📢 Доклад в рацию о нападении на военный объект / КПП", description: "Устав КПС ч. 3.11.2: тревога в рацию при нападении", template: Template { parts: vec![TemplatePart::Text("/r [РОиО/ВЧ] Докладывает ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(". Внимание всем постам! Нападение на территорию Воинской части №12132! Занять круговую оборону!".into()),] } },
 RpCard { title: "🔍 Досмотр транспорта на КПП части", description: "Устав КПС ч. 3.10.3: проверка служебного/гражданского авто", template: Template { parts: vec![TemplatePart::Text("/do В руках находится служебный досмотровый фонарь.\n/me проверил багажное отделение и салон автомобиля на предмет запрещенных предметов и несанкционированного провоза лиц".into()),] } },
],
1 => vec![
 RpCard { title: "🪪 Показать удостоверение в чат", description: "Официальная РП отыгровка удостоверения со всеми вашими данными", template: Template { parts: vec![TemplatePart::Text("/do В нагрудном кармане форменной куртки находится служебное удостоверение.\n/me достал удостоверение сотрудника ".into()),TemplatePart::Field(ProfileField::Organization),TemplatePart::Text(" на имя ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(" (должность: ".into()),TemplatePart::Field(ProfileField::Role),TemplatePart::Text(", жетон: #".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text(") и предъявил гражданину в развернутом виде\n/do В удостоверении указаны действующие реквизиты сотрудника ".into()),TemplatePart::Field(ProfileField::Organization),TemplatePart::Text(".".into()),] } },
 RpCard { title: "📢 Голосовое представление", description: "Текст для речи в голосовой чат при остановке или проверке документов", template: Template { parts: vec![TemplatePart::Text("\"Здравия желаю! ".into()),TemplatePart::Field(ProfileField::Role),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Organization),TemplatePart::Text(", ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(", жетон #".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text(". Назовите причину нахождения здесь и предъявите ваши документы.\"".into()),] } },
 RpCard { title: "📜 Зачитать Миранду от своего имени", description: "Отыгровка жетона и прав задержанного по Процессуальному Кодексу", template: Template { parts: vec![TemplatePart::Text("/me указал на свой нагрудный жетон #".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text("\n/do В кармане находится памятка процессуальных прав задержанного.\n/me достал памятку и чётко зачитал гражданину правило Миранды:\n\"Вы имеете право хранить молчание. Всё, что вы скажете, может и будет использовано против вас. Вы имеете право на один телефонный звонок (до 3 минут) и на адвоката. Вы понимаете свои права?\"".into()),] } },
 RpCard { title: "🛑 Мегафон: Требование об остановке т/с", description: "Законное требование сотрудника при погоне", template: Template { parts: vec![TemplatePart::Text("/m [".into()),TemplatePart::Field(ProfileField::Organization),TemplatePart::Text("] Водитель транспортного средства! Прижмитесь к обочине и заглушите двигатель!\n/m В случае неповиновения законному требованию сотрудника ".into()),TemplatePart::Field(ProfileField::Organization),TemplatePart::Text(" будет открыт огонь по колесам!".into()),] } },
 RpCard { title: "🔍 Первичный обыск задержанного", description: "Отыгровка обыска на оружие согласно ПК РФ", template: Template { parts: vec![TemplatePart::Text("/do На поясе сотрудника ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(" закреплена пара одноразовых перчаток.\n/me надел резиновые перчатки и провел руками по поясу и одежде задержанного\n/me прощупал карманы и скрытые элементы одежды на предмет огнестрельного оружия".into()),] } },
 RpCard { title: "⛓️ Посадка в КПЗ / Передача дежурному", description: "Финальный этап ареста с оформлением личного дела", template: Template { parts: vec![TemplatePart::Text("/do На рабочем столе находится бланк протокола ареста.\n/me заполнил протокол ареста: оформил ".into()),TemplatePart::Field(ProfileField::Rank),TemplatePart::Text(" ".into()),TemplatePart::Field(ProfileField::Name),TemplatePart::Text(" (#".into()),TemplatePart::Field(ProfileField::StaticId),TemplatePart::Text("), передал копию дежурному\n/me открыл решетку камеры предварительного заключения и завел задержанного внутрь".into()),] } },
],
2 => vec![
 RpCard { title: "💰 Ограбление жертвы", description: "Отыгровка грабежа по правилам сервера с оружием", template: Template { parts: vec![TemplatePart::Text("/do На лице персонажа надета криминальная маска.\n\"Руки за голову, без резких движений! Это ограбление, при сопротивлении открываем огонь!\"\n/me убрал оружие за спину, подошел к жертве и быстро проверил карманы\n/do В карманах обнаружен бумажник с наличными средствами.\n/me достал купюры и убрал к себе в карман".into()),] } },
 RpCard { title: "🪢 Связывание и мешок на голову", description: "Отыгровка похищения или захвата заложника", template: Template { parts: vec![TemplatePart::Text("/do В рюкзаке лежат крепкие пластиковые стяжки и плотный тканевый мешок.\n/me завел руки человека за спину и плотно затянул пластиковые стяжки на запястьях\n/me натянул тканевый мешок на голову человека, ограничив ему обзор".into()),] } },
 RpCard { title: "🚗 Посадка в багажник / салон", description: "Транспортировка похищенного", template: Template { parts: vec![TemplatePart::Text("/me открыл крышку багажника автомобиля\n/me пригнул голову связанного человека и аккуратно поместил его в багажное отделение\n/me захлопнул крышку багажника и заблокировал замки".into()),] } },
 RpCard { title: "⚔️ Отбитие союзника (Исключение PG п. 4.8)", description: "Законное требование к госникам отпустить союзника", template: Template { parts: vec![TemplatePart::Text("\"Оружие на землю и отошли от нашего человека на пять шагов! Считаю до пяти, иначе открываем огонь на поражение!\"".into()),] } },
],
 _ => unreachable!(),
 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MissingField;

    fn character() -> CharacterProfile {
        CharacterProfile {
            name: Some("Имя".into()),
            organization: Some("Текущая организация".into()),
            role: Some("Должность".into()),
            rank: Some("Звание".into()),
            static_id: Some("123".into()),
            badge: Some("другой жетон".into()),
        }
    }

    #[test]
    fn all_original_profiles_and_branches() {
        let ids = [
            "gibdd", "mvd", "fsb", "rosgvard", "fsin", "prok", "gov", "army", "cgb", "codd",
            "advokat", "crime", "family", "trucker", "civil",
        ];
        assert_eq!(ORGANIZATIONS.len(), ids.len());
        for id in ids {
            let org = organization(id).unwrap();
            assert!(!org.name.is_empty() && !org.badge.is_empty() && !org.icon.is_empty());
            assert!(!org.default_rank.is_empty() && !org.default_role.is_empty());
            assert!(!org.chips.is_empty());
            let cards = rp_cards(org);
            assert_eq!(
                cards.len(),
                if org.id == "army" || org.is_state {
                    6
                } else {
                    4
                }
            );
            for card in cards {
                assert!(!card.title.is_empty() && !card.description.is_empty());
                let result = card.render(&character()).unwrap();
                assert!(!result.is_empty());
                assert!(!result.contains("@@"));
                let expected_missing: Vec<_> = card
                    .template
                    .parts
                    .iter()
                    .filter_map(|p| {
                        if let TemplatePart::Field(f) = p {
                            Some(MissingField(*f))
                        } else {
                            None
                        }
                    })
                    .collect();
                if expected_missing.is_empty() {
                    assert_eq!(card.render(&CharacterProfile::default()).unwrap(), result);
                } else {
                    assert_eq!(
                        card.render(&CharacterProfile::default()),
                        Err(expected_missing)
                    );
                }
            }
        }
        assert!(organization("unknown").is_none());
    }

    #[test]
    fn substitution_and_missing_fields_are_explicit() {
        let card = &rp_cards(organization("gibdd").unwrap())[0];
        let result = card.render(&character()).unwrap();
        assert!(result.contains("сотрудника Текущая организация на имя Звание Имя"));
        assert!(result.contains("жетон: #123"));
        assert!(!result.contains("другой жетон"));
        let mut p = character();
        p.organization = Some("  ".into());
        assert_eq!(
            card.render(&p),
            Err(vec![
                MissingField(ProfileField::Organization),
                MissingField(ProfileField::Organization)
            ])
        );
        p = character();
        p.static_id = None;
        assert_eq!(
            card.render(&p),
            Err(vec![MissingField(ProfileField::StaticId)])
        );
        assert_eq!(
            credentials_template().render(&character()).unwrap(),
            "Звание Имя, Должность Текущая организация (статик: #123)"
        );
        assert_eq!(miranda_template(" цитата ").render(&character()).unwrap(),
            "/me показал гражданину нагрудный жетон #123\n/do В кармане сотрудника находится памятка с правами задержанного.\n/me достал памятку и зачитал гражданину правило Миранды:\n\"цитата\"");
        assert_eq!(
            miranda_template("").render(&CharacterProfile::default()),
            Err(vec![MissingField(ProfileField::StaticId)])
        );
    }
}
