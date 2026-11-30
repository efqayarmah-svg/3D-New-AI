//! Russian editor catalog, keyed by the original Portuguese text.

#[allow(clippy::too_many_lines, clippy::match_same_arms)]
pub(super) fn translation(pt: &str) -> Option<&'static str> {
    Some(match pt {
        " · arco" => " · дуга",
        " (cópia)" => " (копия)",
        "Nova casa" => "Новый дом",
        "Versão {}" => "Версия {}",
        "A tarefa termina sozinha em segundo plano; o resultado é descartado." => {
            "Задача завершится сама в фоне; её результат будет отброшен."
        }
        "Abrindo imagens e modelos" => "Открытие изображений и моделей",
        "Abrindo projeto" => "Открытие проекта",
        "Desenhando a planta" => "Отрисовка плана",
        "Exportando" => "Экспорт",
        "Extraindo imagens e modelos" => "Извлечение изображений и моделей",
        "Forçar e encerrar a espera" => "Прервать и перестать ждать",
        "Gravando o projeto" => "Запись проекта",
        "Guardando imagens e modelos" => "Сохранение изображений и моделей",
        "Importando modelo" => "Импорт модели",
        "Lendo o arquivo" => "Чтение файла",
        "Lendo o projeto" => "Чтение проекта",
        "Montando o modelo 3D" => "Построение 3D-модели",
        "Parando…" => "Остановка…",
        "Salvando projeto" => "Сохранение проекта",
        "Trabalhando…" => "Выполнение…",
        "⚠ Espera encerrada — a tarefa termina em segundo plano." => {
            "⚠ Ожидание прервано — задача завершится в фоне."
        }
        "Ajustar ao telhado" => "Подогнать под крышу",
        "Código de obras" => "Строительные нормы",
        "Embutir peça no móvel selecionado" => "Встроить предмет в выбранную мебель",
        "Embutido:" => "Встроено:",
        "Armários na parede" => "Шкафы у стены",
        "Armários na parede…" => "Шкафы у стены…",
        "Balcões" => "Нижние шкафы",
        "Aéreos" => "Навесные шкафы",
        "Lista de corte…" => "Раскрой…",
        "Lista de corte" => "Раскрой",
        "{} peça de marcenaria|{} peças de marcenaria" => {
            "{} предмет корпусной мебели|{} предмета корпусной мебели|{} предметов корпусной мебели"
        }
        "{} grupo desenhado|{} grupos desenhados" => {
            "{} нарисованная группа|{} нарисованные группы|{} нарисованных групп"
        }
        "{} e {}." => "{} и {}.",
        "Salvar como" => "Сохранить как",
        "Chapa da marcenaria" => "Плита для корпусной мебели",
        "Serra" => "Пропил",
        "Refilo por lado" => "Обрезка кромки с каждой стороны",
        "{}: {}" => "{}: {}",
        "{} peça|{} peças" => "{} деталь|{} детали|{} деталей",
        "{} chapa|{} chapas" => "{} плита|{} плиты|{} плит",
        "Maior que a chapa, prever emenda ou chapa maior: {}" => {
            "Больше плиты, нужна стыковка или плита большего размера: {}"
        }
        "Nome da peça" => "Название детали",
        "Qtd" => "Кол-во",
        "Comprimento × largura" => "Длина × ширина",
        "Fita" => "Кромка",
        "Ferragens" => "Фурнитура",
        "Fora da lista, não é chapa: {}" => "Не включено в список, не плитный материал: {}",
        "Lista de corte salva em {}" => "Раскрой сохранён в {}",
        "Chapa da caixa" => "Плита корпуса",
        "Chapa das frentes" => "Плита фасадов",
        "a mesma da caixa" => "как у корпуса",
        "Portas basculantes (abrem para cima)" => "Подъёмные дверцы (открываются вверх)",
        "Entre a norma e a lei do município, prevalece o mais restritivo." => {
            "Из нормы и местного закона применяется более строгое требование."
        }
        "Fontes desta revisão:" => "Источники этой проверки:",
        "Não informado" => "Не указано",
        "Torres / guarda-roupa" => "Пеналы / шкафы для одежды",
        "Pia centrada em" => "Центр мойки на расстоянии",
        "Cooktop centrado em" => "Центр варочной панели на расстоянии",
        "descreve" => "описывает",
        "do início da parede" => "от начала стены",
        "Bancada de pedra por cima" => "Каменная столешница сверху",
        "Frentes" => "Фасады",
        "Gaveteiros" => "Ящичные модули",
        "automático" => "авто",
        "Pré-visualizar" => "Предпросмотр",
        "Criar armários" => "Создать шкафы",
        "Criado (Ctrl+Z desfaz):" => "Создано (Ctrl+Z — отменить):",
        "Prévia:" => "Предпросмотр:",
        "doutrina" => "доктрина",
        "mede" => "измеряет",
        "obriga" => "обязывает",
        "portas" => "двери",
        "gaveteiro" => "ящики",
        "porta-temperos" => "бутылочница",
        "canto cego" => "слепой угол",
        "cabideiro" => "штанга для одежды",
        "referencia" => "ссылается",
        "sobre a geladeira" => "над холодильником",
        "pia" => "мойка",
        "tamponamento" => "декоративная панель",
        "bancada" => "столешница",
        "Ergonomia" => "Эргономика",
        "Ergonomia…" => "Эргономика…",
        "Moradores" => "Жильцы",
        "Crianças" => "Дети",
        "Idosos" => "Пожилые",
        "Altura de quem cozinha" => "Рост того, кто готовит",
        "Alguém usa cadeira de rodas (NBR 9050)" => {
            "Кто-то передвигается на кресле-коляске (NBR 9050)"
        }
        "Incluir elétrica na nota" => "Учитывать электрику в оценке",
        "Incluir hidráulica na nota" => "Учитывать сантехнику в оценке",
        "Pendências fora do escopo continuam visíveis. A nota não certifica o projeto." => {
            "Замечания вне области оценки остаются видимыми. Оценка не является сертификацией проекта."
        }
        "Fora do escopo da nota" => "Вне области оценки",
        "nota de habitabilidade" => "оценка пригодности для жизни",
        "lugares para dormir" => "спальных мест",
        "banheiros" => "санузлов",
        "à mesa" => "за столом",
        "na sala" => "в гостиной",
        "de guarda-roupa" => "шкафов для одежды",
        "Nada a apontar para esses moradores." => "Для этих жильцов замечаний нет.",
        "Selecionar na planta" => "Выделить на плане",
        "Aplicar correção" => "Применить исправление",
        "Correção aplicada (Ctrl+Z desfaz)." => "Исправление применено (Ctrl+Z — отменить).",
        " · luz" => " · свет",
        "(cópia)" => "(копия)",
        "Abrir" => "Открыть",
        "Abrir (Ctrl+O)" => "Открыть (Ctrl+O)",
        "Abrir link" => "Открыть ссылку",
        "Abrir…" => "Открыть…",
        "Adicionar texto" => "Добавить надпись",
        "Adicionar um andar acima do mais alto" => "Добавить этаж над самым верхним",
        "Afastamento" => "Отступ",
        "Afastar (Ctrl -)" => "Отдалить (Ctrl -)",
        "Ajuda" => "Справка",
        "Quadro de cargas e NBR 5410" => "Таблица нагрузок и NBR 5410",
        "Nenhum circuito: atribua os pontos a circuitos (MCP electrical assign)." => {
            "Нет линий: распределите точки по линиям (MCP electrical assign)."
        }
        "Circuito" => "Линия",
        "Pontos" => "Точки",
        "VA" => "ВА",
        "V" => "В",
        "A" => "А",
        "Fio mm²" => "Провод, мм²",
        "Disjuntor" => "Автомат",
        "DR" => "УЗО",
        "Total instalado:" => "Установленная мощность:",
        "Nada a apontar." => "Замечаний нет.",
        "Camadas" => "Слои",
        "Iluminação" => "Освещение",
        "Eletrodomésticos" => "Бытовая техника",
        "Marcenaria" => "Корпусная мебель",
        "Mostrar ou esconder na planta e no 3D" => "Показать или скрыть на плане и в 3D",
        "Mostrar tudo no 3D" => "Показывать всё в 3D",
        "Ligado, o 3D mostra a obra inteira; desligado, esconde o que a planta esconde" => {
            "Включено — 3D показывает всё здание; выключено — скрывает то, что скрыто на плане"
        }
        "Enviar relatórios de erro" => "Отправлять отчёты об ошибках",
        "Ajustes…" => "Настройки…",
        "Alinhamento" => "Выравнивание",
        "Altura" => "Высота",
        "Andar" => "Этаж",
        "Aproximar (Ctrl +)" => "Приблизить (Ctrl +)",
        "Apoiar o projeto" => "Поддержать проект",
        "Apoiar no Buy Me a Coffee" => "Поддержать на Buy Me a Coffee",
        "Abrir o GitHub" => "Открыть GitHub",
        "Agora não" => "Не сейчас",
        "Nova versão {} disponível" => "Доступна новая версия {}",
        "Muita gente usa o 3D New Era AI todos os dias, mas quase ninguém apoia o projeto." => {
            "Многие пользуются 3D New Era AI каждый день, но почти никто не поддерживает проект."
        }
        "Se a ferramenta é útil para você, considere apoiar no Buy Me a Coffee." => {
            "Если программа вам полезна, поддержите её на Buy Me a Coffee."
        }
        "Arco" => "Дуга",
        "Arquitetura" => "Архитектура",
        "Arquivo" => "Файл",
        "Arraste para mover a vista" => "Перетащите, чтобы сдвинуть вид",
        "Arraste: girar · Shift/botão do meio: mover · Scroll: zoom · F: enquadrar" => {
            "Перетаскивание: вращение · Shift/средняя кнопка: сдвиг · Колесо мыши: масштаб · F: показать всё"
        }
        "Atalhos e ferramentas" => "Сочетания клавиш и инструменты",
        "Automático (símbolos e vista de cima dos modelos)" => {
            "Автоматически (символы и вид сверху для моделей)"
        }
        "Autor" => "Автор",
        "Boa" => "Хорошо",
        "Buscar: cama, janela, sofá…" => "Поиск: кровать, окно, диван…",
        "Calibrar e posicionar" => "Калибровать и разместить",
        "Calibrar escala da imagem" => "Калибровать масштаб изображения",
        "Cancelar" => "Отмена",
        "Casa e bússola" => "Дом и компас",
        "Casa e bússola…" => "Дом и компас…",
        "Catálogo" => "Каталог",
        "Catálogo de origem" => "Исходный каталог",
        "Centro" => "Центр",
        "Centro (x, y)" => "Центр (x, y)",
        "Clique dois pontos de medida conhecida · arraste para posicionar a imagem" => {
            "Щёлкните две точки с известным расстоянием · перетащите, чтобы разместить изображение"
        }
        "Clique e depois clique na planta para posicionar" => {
            "Щёлкните, затем щёлкните на плане, чтобы разместить"
        }
        "Clique onde o texto deve ficar" => "Щёлкните там, где должна быть надпись",
        "Colar" => "Вставить",
        "Comparar" => "Сравнить",
        "Comparar as versões" => "Сравнить версии",
        "Comparar versões" => "Сравнить версии",
        "Comprimento" => "Длина",
        "Comprimento exato da parede sendo desenhada" => "Точная длина рисуемой стены",
        "Contorno" => "Контур",
        "Contínuo" => "Сплошная",
        "Copiar" => "Копировать",
        "Copiar · Recortar · Colar · Duplicar" => {
            "Копировать · Вырезать · Вставить · Дублировать"
        }
        "Cor" => "Цвет",
        "Cotar paredes selecionadas" => "Проставить размеры выделенных стен",
        "Cotas automáticas (engenharia)" => "Автоматические размеры (инженерные)",
        "Criar cotas" => "Создать размеры",
        "Criar cômodos" => "Создать помещения",
        "Criar foto" => "Создать фото",
        "Criar foto…" => "Создать фото…",
        "Criar vídeo" => "Создать видео",
        "Criar vídeo…" => "Создать видео…",
        "Pontos do caminho" => "Точки маршрута",
        "Adicionar ponto atual" => "Добавить текущую точку",
        "Ative o visitante na vista 3D" => "Включите виртуального посетителя в 3D-виде",
        "Órbita aérea" => "Облёт по орбите",
        "Limpar" => "Очистить",
        "Quadros por segundo" => "Кадров в секунду",
        "Velocidade" => "Скорость",
        "Gerar vídeo…" => "Создать видео…",
        "Vídeo salvo em" => "Видео сохранено в",
        "quadros" => "кадров",
        "Sol pela bússola e hora" => "Солнце по компасу и времени",
        "Vista 3D" => "3D-вид",
        "Mostrar em 3D" => "Показать в 3D",
        "Inclinação" => "Наклон",
        "Deitado" => "Лёжа",
        "Em pé" => "Стоя",
        "Editor no navegador" => "Редактор в браузере",
        "Disponível no aplicativo para desktop." => "Доступно в настольном приложении.",
        "No navegador, exporte em .glb." => "В браузере экспортируйте в .glb.",
        "Nenhum plugin instalado" => "Нет установленных плагинов",
        "Pastas" => "Папки",
        "Rodando" => "Выполняется",
        "concluído" => "готово",
        "Acompanha as paredes" => "Повторяет контур стен",
        "O contorno é detectado pelas paredes e divisores e se ajusta quando eles mudam" => {
            "Контур определяется по стенам и разделителям и подстраивается при их изменении"
        }
        "Ambientes" => "Помещения",
        "Divisor de ambiente" => "Разделитель помещений",
        "Separa ambientes sem parede (ex.: sala e jantar integrados)" => {
            "Разделяет помещения без стены (напр., совмещённые гостиная и столовая)"
        }
        "Escala vertical" => "Вертикальный масштаб",
        "Diferente" => "Разные",
        "Criar paredes" => "Создать стены",
        "Curva suave" => "Плавная кривая",
        "Cômodos" => "Помещения",
        "Da sua biblioteca de modelos. Clique para pôr no centro da planta" => {
            "Из вашей библиотеки моделей. Щёлкните, чтобы поставить в центр плана"
        }
        "Descartar" => "Отменить",
        "Descrição" => "Описание",
        "Desenhar linhas" => "Рисовать линии",
        "Desfazer" => "Отменить",
        "Desfazer (Ctrl+Z)" => "Отменить (Ctrl+Z)",
        "Desfazer · Refazer (inclusive o que a IA fez)" => {
            "Отменить · Повторить (включая действия ИИ)"
        }
        "Desliga o ímã (ângulos de 15°, pontos e grade)" => {
            "Отключает привязку (углы с шагом 15°, точки и сетка)"
        }
        "Detalhes: marca, modelo e link" => "Подробности: марка, модель и ссылка",
        "Digitar número + Enter" => "Ввести число + Enter",
        "Direita" => "Справа",
        "Disco" => "Диск",
        "Distância real" => "Реальное расстояние",
        "Dividir parede ao meio" => "Разделить стену пополам",
        "Diâmetro" => "Диаметр",
        "Dobradiça à direita" => "Петли справа",
        "Duplicar" => "Дублировать",
        "Duplicar versão atual" => "Дублировать текущую версию",
        "Duplicar versão · Próxima versão (guias)" => {
            "Дублировать версию · Следующая версия (вкладки)"
        }
        "Duplo clique" => "Двойной щелчок",
        "Editar" => "Правка",
        "Editar andar…" => "Изменить этаж…",
        "Elevação" => "Высота над полом",
        "Elevação do piso" => "Уровень пола",
        "Elétrica" => "Электрика",
        "Elétrica (tomadas, luz, cabos)" => "Электрика (розетки, свет, кабели)",
        "Encerra paredes · fecha/detecta cômodo · cota parede · modifica" => {
            "Завершает стены · замыкает/находит помещение · ставит размер стены · изменяет"
        }
        "Enquadrar (Ctrl+0)" => "Показать всё (Ctrl+0)",
        "Enquadrar 3D" => "Показать всё в 3D",
        "Enquadrar planta" => "Показать весь план",
        "Escala" => "Масштаб",
        "Escala calibrada. Arraste para posicionar a imagem ou troque de ferramenta." => {
            "Масштаб откалиброван. Перетащите, чтобы разместить изображение, или смените инструмент."
        }
        "Espelhado" => "Зеркально",
        "Espessura" => "Толщина",
        "Espessura da laje" => "Толщина перекрытия",
        "Esquerda" => "Слева",
        "Esta versão e o histórico dela serão removidos do projeto." => {
            "Эта версия и её история будут удалены из проекта."
        }
        "Estilo" => "Стиль",
        "Excluir" => "Удалить",
        "Excluir andar" => "Удалить этаж",
        "Exibir" => "Вид",
        "Exportar 3D" => "Экспорт 3D",
        "Exportar planta" => "Экспорт плана",
        "Fechada" => "Замкнутая",
        "Fechar" => "Закрыть",
        "Fechar versão" => "Закрыть версию",
        "Fim" => "Конец",
        "Fim (x, y)" => "Конец (x, y)",
        "Grupo" => "Группа",
        "Hidráulica" => "Сантехника",
        "Hora do dia" => "Время суток",
        "Imagem" => "Изображение",
        "Imagem de fundo" => "Подложка",
        "Imagem…" => "Изображение…",
        "Imagens" => "Изображения",
        "Importar imagem de fundo" => "Импортировать подложку",
        "Importar modelo 3D…" => "Импортировать 3D-модель…",
        "Importar…" => "Импортировать…",
        "Informações" => "Информация",
        "Início" => "Начало",
        "Início (x, y)" => "Начало (x, y)",
        "Itálico" => "Курсив",
        "Lado direito" => "Правая сторона",
        "Lado esquerdo" => "Левая сторона",
        "Largura" => "Ширина",
        "Legenda de símbolos (elétrica e hidráulica)" => {
            "Условные обозначения (электрика и сантехника)"
        }
        "Licença" => "Лицензия",
        "Linhas (tubulação / eletroduto)" => "Линии (трубы / кабель-каналы)",
        "Link" => "Ссылка",
        "MCP desligado" => "MCP выключен",
        "Manter proporções" => "Сохранять пропорции",
        "Marca" => "Марка",
        "Me paga um café" => "Buy Me a Coffee",
        "Medida" => "Размер",
        "Minha biblioteca" => "Моя библиотека",
        "Modelo" => "Модель",
        "Modelo da biblioteca posicionado. Arraste para o lugar." => {
            "Модель из библиотеки размещена. Перетащите её на место."
        }
        "Modelo importado. Ajuste medidas com Enter ou pelas alças." => {
            "Модель импортирована. Задайте размеры клавишей Enter или маркерами."
        }
        "Modelos 3D" => "3D-модели",
        "Modificar andar" => "Изменить этаж",
        "Modificar cota" => "Изменить размер",
        "Modificar cômodo" => "Изменить помещение",
        "Modificar linha" => "Изменить линию",
        "Modificar parede" => "Изменить стену",
        "Modificar texto" => "Изменить надпись",
        "Modificar · Excluir · Cancelar" => "Изменить · Удалить · Отмена",
        "Modificar…" => "Изменить…",
        "Mostrar bússola" => "Показать компас",
        "Move a seleção 1 cm (10 cm)" => "Сдвигает выделение на 1 см (10 см)",
        "Mover vista" => "Сдвинуть вид",
        "Máxima" => "Наилучшее",
        "Móveis" => "Мебель",
        "Móveis na planta" => "Мебель на плане",
        "Nada encontrado." => "Ничего не найдено.",
        "Negrito" => "Жирный",
        "Nenhum espaço fechado por paredes aqui" => "Здесь нет пространства, замкнутого стенами",
        "Nenhum ponto" => "Нет точек",
        "Nenhum ponto de vista salvo" => "Нет сохранённых точек обзора",
        "Nome" => "Название",
        "Nome do projeto" => "Название проекта",
        "Norte" => "Север",
        "Nova versão da planta" => "Новая версия плана",
        "Nova versão em branco" => "Новая пустая версия",
        "Novo" => "Создать",
        "Novo (Ctrl+N)" => "Создать (Ctrl+N)",
        "Níveis na mesma elevação funcionam como layouts alternativos" => {
            "Уровни на одной высоте служат альтернативными вариантами планировки"
        }
        "O andar e tudo o que está nele serão removidos (dá para desfazer)." => {
            "Этаж и всё, что на нём, будут удалены (можно отменить)."
        }
        "O projeto tem alterações que ainda não foram salvas." => {
            "В проекте есть несохранённые изменения."
        }
        "OBJ + MTL…" => "OBJ + MTL…",
        "OK" => "OK",
        "Opacidade" => "Непрозрачность",
        "Ordem (mesma elevação)" => "Порядок (на одной высоте)",
        "PDF (A3, ajustado à folha)…" => "PDF (A3, по размеру листа)…",
        "PDF 1:100…" => "PDF 1:100…",
        "PDF 1:50…" => "PDF 1:50…",
        "PNG…" => "PNG…",
        "Paredes" => "Стены",
        "Inteiras" => "Целиком",
        "Recortadas" => "В разрезе",
        "Baixas" => "Опущены",
        "Todas as paredes em pé" => "Все стены стоят",
        "As paredes da frente descem para mostrar os cômodos" => {
            "Передние стены опускаются, чтобы показать помещения"
        }
        "Todas as paredes descem" => "Все стены опускаются",
        "Personalizada" => "Своя",
        "Peça" => "Плитка",
        "Pintura" => "Краска",
        "Piso" => "Пол",
        "Planta" => "План",
        "Pontilhado" => "Пунктир",
        "Posição (x, y)" => "Положение (x, y)",
        "Potência da luz" => "Мощность света",
        "Preço" => "Цена",
        "Problemas" => "Проблемы",
        "Profundidade" => "Глубина",
        "Projeto em edição: novos símbolos e linhas vão para ele" => {
            "Редактируемый проект: новые символы и линии попадают в него"
        }
        "Projetos (3D New Era AI, Sweet Home 3D)" => "Проекты (3D New Era AI, Sweet Home 3D)",
        "Pé-direito" => "Высота потолка",
        "Qualidade" => "Качество",
        "Quantitativos" => "Ведомость объёмов",
        "Rascunho" => "Черновик",
        "Recentes" => "Недавние",
        "Recortar" => "Вырезать",
        "Refazer" => "Повторить",
        "Refazer (Ctrl+Shift+Z)" => "Повторить (Ctrl+Shift+Z)",
        "Referências dos cômodos" => "Обозначения помещений",
        "Remover imagem" => "Удалить изображение",
        "Renderizar" => "Рендер",
        "Renomear" => "Переименовать",
        "Rotação" => "Поворот",
        "SVG em escala real…" => "SVG в реальном масштабе…",
        "Sair" => "Выход",
        "Salvar" => "Сохранить",
        "Salvar (Ctrl+S)" => "Сохранить (Ctrl+S)",
        "Salvar PNG…" => "Сохранить PNG…",
        "Salvar alterações?" => "Сохранить изменения?",
        "Salvar como…" => "Сохранить как…",
        "Salvar ponto de vista" => "Сохранить точку обзора",
        "Scroll · botão do meio · F" => "Колесо мыши · средняя кнопка · F",
        "Selecionar" => "Выделить",
        "Selecionar tudo" => "Выделить всё",
        "Selecionar · Mover vista · Paredes · Cômodos · Cotas · Texto" => {
            "Выделить · Сдвинуть вид · Стены · Помещения · Размеры · Надписи"
        }
        "Sem acabamento" => "Без отделки",
        "Sem nome" => "Без названия",
        "Sem seta" => "Без стрелки",
        "Seta aberta" => "Открытая стрелка",
        "Seta cheia" => "Сплошная стрелка",
        "Setas (+Shift)" => "Стрелки (+Shift)",
        "Shift (segurado)" => "Shift (удерживать)",
        "Sweet Home 3D" => "Sweet Home 3D",
        "Símbolos arquitetônicos" => "Архитектурные обозначения",
        "Tamanho" => "Размер",
        "Teto" => "Потолок",
        "Texto" => "Надпись",
        "Tipo" => "Тип",
        "Tracejado" => "Штриховая",
        "Traço" => "Штрих",
        "Traço e dois pontos" => "Штрих-пунктир с двумя точками",
        "Traço e ponto" => "Штрих-пунктир",
        "Térreo" => "Первый этаж",
        "Unidade" => "Единица измерения",
        "Unir paredes selecionadas" => "Объединить выделенные стены",
        "Usa o ponto de vista atual da vista 3D (aérea ou visitante)." => {
            "Использует текущую точку обзора 3D-вида (вид сверху или виртуальный посетитель)."
        }
        "Ver" => "Вид",
        "Versão" => "Версия",
        "Visitante" => "Виртуальный посетитель",
        "Vista de cima de todos" => "Вид сверху для всех",
        "Visualização 3D requer o backend wgpu." => "Для 3D-вида требуется бэкенд wgpu.",
        "Visão aérea" => "Вид сверху",
        "Frente" => "Спереди",
        "Trás" => "Сзади",
        "Topo" => "Сверху",
        "Visível" => "Видимый",
        "Visível no 3D" => "Видимый в 3D",
        "Zoom · mover vista · enquadrar" => "Масштаб · сдвиг вида · вписать",
        "glTF binário (.glb)…" => "Двоичный glTF (.glb)…",
        "peças" => "элементов",
        "Área" => "Площадь",
        "Área na planta" => "Площадь на плане",
        "Ângulo" => "Угол",
        "Cotas" => "Размеры",
        "Textos" => "Надписи",
        "Linhas" => "Линии",
        "paredes" => "стен",
        "cômodos" => "помещений",
        "móveis" => "предметов мебели",
        "grupo de" => "группа из",
        "Sala de estar" => "Гостиная",
        "Sala de jantar" => "Столовая",
        "Cozinha" => "Кухня",
        "Quarto" => "Спальня",
        "Banheiro" => "Ванная",
        "Lavanderia" => "Прачечная",
        "Escritório" => "Кабинет",
        "Portas e janelas" => "Двери и окна",
        "Estrutura" => "Конструкции",
        "Decoração" => "Декор",
        "Área externa" => "Участок",
        "atual" => "текущий",
        "Importado de {} — salve como projeto para manter tudo num arquivo" => {
            "Импортировано из {} — сохраните как проект, чтобы всё хранилось в одном файле"
        }
        "Aberto: {}" => "Открыто: {}",
        " · {} aviso(s)" => " · предупреждений: {}",
        "⚠ Não foi possível abrir {}: {}" => "⚠ Не удалось открыть {}: {}",
        "Pontos de vista ({})" => "Точки обзора ({})",
        "Ponto de vista {}" => "Точка обзора {}",
        "Salvo em {}" => "Сохранено в {}",
        "⚠ Não foi possível salvar: {}" => "⚠ Не удалось сохранить: {}",
        "Modelo 3D exportado para {}" => "3D-модель экспортирована в {}",
        "⚠ Falha ao exportar: {}" => "⚠ Ошибка экспорта: {}",
        "Planta exportada para {}" => "План экспортирован в {}",
        "⚠ Imagem inválida: {}" => "⚠ Недопустимое изображение: {}",
        "Modificar {} paredes" => "Изменить стены ({})",
        "Modificar {}" => "Изменить {}",
        "{} peças" => "Элементов: {}",
        "Os pontos marcados estão a {} na escala atual." => {
            "Расстояние между отмеченными точками в текущем масштабе: {}."
        }
        "Fechar “{}”?" => "Закрыть «{}»?",
        "Excluir “{}”?" => "Удалить «{}»?",
        "Renderizando… {} s" => "Рендеринг… {} с",
        "Pronta em {} s" => "Готово за {} с",
        "Foto salva em {}" => "Фото сохранено в {}",
        "Mostrar {}" => "Показать {}",
        "Tema" => "Тема",
        "Do sistema" => "Как в системе",
        "Noite" => "Тёмная",
        "Dia" => "Светлая",
        "luz" => "свет",
        "Aparência" => "Внешний вид",
        "Sofá 3 lugares" => "Трёхместный диван",
        "Sofá 2 lugares" => "Двухместный диван",
        "Sofá em L (chaise)" => "Угловой диван (с оттоманкой)",
        "Poltrona" => "Кресло",
        "Poltrona Win" => "Кресло Win",
        "Cadeira Ares" => "Стул Ares",
        "Mesa de centro" => "Журнальный столик",
        "Mesa lateral" => "Приставной столик",
        "Rack de TV" => "Тумба под телевизор",
        "Televisão 55\"" => "Телевизор 55\"",
        "Estante" => "Стеллаж",
        "Tapete" => "Ковёр",
        "Radiador de painel 60×10×50" => "Панельный радиатор 60×10×50",
        "Radiador de painel 100×10×50" => "Панельный радиатор 100×10×50",
        "Radiador de painel 120×10×50" => "Панельный радиатор 120×10×50",
        "Convector elétrico 100×10×45" => "Электрический конвектор 100×10×45",
        "Luminária de piso" => "Торшер",
        "Abajur de mesa" => "Настольная лампа",
        "Spot embutido LED 7 W" => "Встраиваемый светодиодный спот 7 Вт",
        "Pendente" => "Подвесной светильник",
        "Painel LED 60×60 36 W" => "Светодиодная панель 60×60 36 Вт",
        "Fita LED (perfil)" => "Светодиодная лента (в профиле)",
        "Mesa de jantar 4 lugares" => "Обеденный стол на 4 персоны",
        "Mesa de jantar 6 lugares" => "Обеденный стол на 6 персон",
        "Mesa com 4 cadeiras" => "Стол с 4 стульями",
        "Mesa com 6 cadeiras" => "Стол с 6 стульями",
        "Mesa redonda" => "Круглый стол",
        "Cadeira" => "Стул",
        "Aparador" => "Буфет",
        "Geladeira" => "Холодильник",
        "Fogão 4 bocas" => "Плита с 4 конфорками",
        "Bancada com pia" => "Столешница с мойкой",
        "Armário de cozinha (baixo)" => "Нижний кухонный шкаф",
        "Armário aéreo" => "Навесной шкаф",
        "Coifa" => "Вытяжка",
        "Lava-louças" => "Посудомоечная машина",
        "Micro-ondas" => "Микроволновая печь",
        "Cooktop 4 bocas (embutir)" => "Варочная панель на 4 конфорки (встраиваемая)",
        "Cuba de inox (embutir)" => "Мойка из нержавеющей стали (встраиваемая)",
        "Forno de embutir" => "Встраиваемый духовой шкаф",
        "Ilha de cozinha" => "Кухонный остров",
        "Banqueta alta" => "Барный стул",
        "Cama de casal" => "Двуспальная кровать",
        "Cama queen" => "Кровать Queen",
        "Cama king" => "Кровать King",
        "Cama de solteiro" => "Односпальная кровать",
        "Criado-mudo" => "Прикроватная тумба",
        "Guarda-roupa" => "Платяной шкаф",
        "Cômoda" => "Комод",
        "Berço" => "Детская кроватка",
        "Vaso sanitário" => "Унитаз",
        "Gabinete com lavatório" => "Тумба с умывальником",
        "Box de chuveiro" => "Душевой поддон",
        "Box de vidro" => "Стеклянная душевая перегородка",
        "Banheira" => "Ванна",
        "Máquina de lavar" => "Стиральная машина",
        "Secadora" => "Сушильная машина",
        "Tanque" => "Хозяйственная раковина",
        "Escrivaninha" => "Письменный стол",
        "Cadeira de escritório" => "Офисное кресло",
        "Porta" => "Дверь",
        "Porta dupla" => "Двустворчатая дверь",
        "Porta de correr" => "Раздвижная дверь",
        "Portão de garagem" => "Гаражные ворота",
        "Vão livre" => "Проём",
        "Janela" => "Окно",
        "Janela basculante" => "Откидное окно",
        "Porta-janela" => "Балконная дверь",
        "Escada reta" => "Прямая лестница",
        "Pilar" => "Колонна",
        "Coluna redonda" => "Круглая колонна",
        "Sapata" => "Фундаментная подушка",
        "Viga / caibro" => "Балка / стропило",
        "Painel" => "Панель",
        "Telha ondulada" => "Волнистый лист",
        "Gradil de ferro (guarda-corpo de barras verticais)" => {
            "Металлическое ограждение (вертикальные стойки)"
        }
        "Guarda-corpo de vidro laminado com corrimão metálico" => {
            "Ограждение из многослойного стекла с металлическим поручнем"
        }
        "Fechamento de vidro da sacada (envidraçamento retrátil)" => {
            "Остекление балкона (раздвижное)"
        }
        "Caixa" => "Ящик",
        "Planta em vaso" => "Растение в горшке",
        "Floreira" => "Цветочный ящик",
        "Muro / cerca" => "Стена / забор",
        "Piscina" => "Бассейн",
        "Piscina oval" => "Овальный бассейн",
        "Espreguiçadeira" => "Шезлонг",
        "Churrasqueira" => "Мангал",
        "Banco" => "Скамейка",
        "Árvore" => "Дерево",
        "Carro" => "Автомобиль",
        "Tomada baixa (30 cm)" => "Низкая розетка (30 см)",
        "Tomada média (1,10 m)" => "Розетка на средней высоте (1,10 м)",
        "Tomada alta (2,20 m)" => "Высокая розетка (2,20 м)",
        "Interruptor simples" => "Одноклавишный выключатель",
        "Interruptor duplo" => "Двухклавишный выключатель",
        "Interruptor paralelo (three-way)" => "Проходной выключатель",
        "Ponto de luz no teto" => "Светильник на потолке",
        "Arandela (ponto de luz na parede)" => "Бра (светильник на стене)",
        "Quadro de distribuição" => "Распределительный щит",
        "Ponto de ar-condicionado" => "Точка подключения кондиционера",
        "Ponto para chuveiro elétrico" => "Точка подключения электрического душа",
        "Tomada de dados / TV" => "Розетка для данных / ТВ",
        "Ponto de rede RJ45 (Cat 6)" => "Сетевая розетка RJ45 (Cat 6)",
        "Ponto de TV (coaxial)" => "ТВ-розетка (коаксиальная)",
        "Ponto de Wi-Fi no teto (access point)" => "Точка Wi-Fi на потолке (точка доступа)",
        "Quadro de telecomunicações (rack / DG)" => "Телекоммуникационный шкаф (стойка / кросс)",
        "Campainha" => "Дверной звонок",
        "Torre de tomadas retrátil de embutir (furo 60 mm, 3 tomadas, plugue)" => {
            "Выдвижной встраиваемый блок розеток (отверстие 60 мм, 3 розетки, вилка)"
        }
        "Torre de tomadas automática com indução (furo 85 mm, ligada à instalação)" => {
            "Автоматический блок розеток с индукционной зарядкой (отверстие 85 мм, стационарное подключение)"
        }
        "Torre de 4 tomadas + USB e indução (furo 100 mm)" => {
            "Блок на 4 розетки + USB и индукционная зарядка (отверстие 100 мм)"
        }
        "Caixa de tomadas de mesa (4 tomadas, RJ45, USB, HDMI; recorte 120×335 mm)" => {
            "Настольный блок розеток (4 розетки, RJ45, USB, HDMI; вырез 120×335 мм)"
        }
        "Tomada de embutir em móvel (furo 35 mm)" => {
            "Мебельная встраиваемая розетка (отверстие 35 мм)"
        }
        "Relé de automação (atrás do interruptor ou da luminária)" => {
            "Реле автоматизации (за выключателем или светильником)"
        }
        "Interruptor inteligente" => "Умный выключатель",
        "Dimmer" => "Диммер",
        "Sensor de presença de teto" => "Потолочный датчик присутствия",
        "Fechadura eletrônica" => "Электронный замок",
        "Ponto de água fria" => "Точка холодной воды",
        "Ponto de água quente" => "Точка горячей воды",
        "Ponto de esgoto" => "Точка канализации",
        "Caixa sifonada 150×150×50 (ralo)" => "Сифонный трап 150×150×50",
        "Caixa sifonada 100×150×50 (ralo)" => "Сифонный трап 100×150×50",
        "Caixa sifonada 150×185×75 (ralo)" => "Сифонный трап 150×185×75",
        "Ralo sifonado 100 mm (fecho hídrico curto)" => {
            "Сифонный трап 100 мм (низкий гидрозатвор)"
        }
        "Ralo seco 100 mm" => "Сухой трап 100 мм",
        "Ralo linear 70 cm (sem sifão)" => "Линейный трап 70 см (без сифона)",
        "Ralo linear sifonado 70 cm" => "Линейный трап с сифоном 70 см",
        "Ralo de águas pluviais (varanda descoberta, terraço)" => {
            "Ливневый трап (открытый балкон, терраса)"
        }
        "Registro" => "Запорный кран",
        "Caixa de gordura" => "Жироуловитель",
        "Grelha de ventilação permanente (gás)" => "Постоянная вентиляционная решётка (газ)",
        "Tubo de ventilação" => "Фановая труба",
        "Caixa de inspeção" => "Смотровой колодец",
        "Hidrômetro" => "Счётчик воды",
        "Ponto de gás" => "Точка подключения газа",
        "Drywall 73 mm" => "Гипсокартон 73 мм",
        "Drywall 95 mm" => "Гипсокартон 95 мм",
        "Drywall 115 mm" => "Гипсокартон 115 мм",
        "Drywall 120 mm chapa dupla" => "Гипсокартон 120 мм, двойная обшивка",
        "Tijolo cerâmico 9 cm" => "Керамический кирпич 9 см",
        "Tijolo cerâmico 14 cm" => "Керамический кирпич 14 см",
        "Tijolo cerâmico 19 cm" => "Керамический кирпич 19 см",
        "Bloco de concreto 14 cm" => "Бетонный блок 14 см",
        "Bloco de concreto 19 cm" => "Бетонный блок 19 см",
        "Parede de concreto 10 cm" => "Бетонная стена 10 см",
        "Concreto armado 15 cm" => "Железобетон 15 см",
        "Steel frame 14 cm" => "Стальной каркас 14 см",
        "Wood frame 10 cm" => "Деревянный каркас 10 см",
        "Divisória de vidro" => "Стеклянная перегородка",
        "Montante 48 mm + 1 chapa de 12,5 mm em cada face" => {
            "Стойка 48 мм + 1 лист 12,5 мм с каждой стороны"
        }
        "Montante 70 mm + 1 chapa de 12,5 mm em cada face" => {
            "Стойка 70 мм + 1 лист 12,5 мм с каждой стороны"
        }
        "Montante 90 mm + 1 chapa de 12,5 mm em cada face" => {
            "Стойка 90 мм + 1 лист 12,5 мм с каждой стороны"
        }
        "Montante 70 mm + 2 chapas de 12,5 mm em cada face (acústica)" => {
            "Стойка 70 мм + 2 листа 12,5 мм с каждой стороны (звукоизоляция)"
        }
        "Bloco de 9 cm + reboco de 2,5 cm em cada face" => {
            "Блок 9 см + штукатурка 2,5 см с каждой стороны"
        }
        "Bloco de 14 cm + reboco de 2,5 cm em cada face" => {
            "Блок 14 см + штукатурка 2,5 см с каждой стороны"
        }
        "Bloco de 19 cm + reboco de 2,5 cm em cada face" => {
            "Блок 19 см + штукатурка 2,5 см с каждой стороны"
        }
        "Bloco estrutural de 14 cm + revestimento de 1,5 cm em cada face" => {
            "Конструкционный блок 14 см + отделка 1,5 см с каждой стороны"
        }
        "Bloco estrutural de 19 cm + revestimento de 1,5 cm em cada face" => {
            "Конструкционный блок 19 см + отделка 1,5 см с каждой стороны"
        }
        "Concreto moldado in loco, sistema parede de concreto" => {
            "Монолитный бетон, система монолитных стен"
        }
        "Parede estrutural de concreto armado" => "Несущая железобетонная стена",
        "Perfil 90 mm + OSB e placa cimentícia/gesso" => {
            "Профиль 90 мм + OSB и цементная/гипсовая плита"
        }
        "Estrutura de madeira com fechamento em chapas" => "Деревянный каркас с обшивкой листами",
        "Vidro temperado de 10 mm" => "Закалённое стекло 10 мм",
        "Madeira (réguas)" => "Дерево (доска)",
        "Taco espinha de peixe" => "Паркет «ёлочка»",
        "Porcelanato / cerâmica" => "Керамогранит / керамическая плитка",
        "Azulejo metrô" => "Плитка «кабанчик»",
        "Tijolo aparente" => "Открытый кирпич",
        "Pedra" => "Камень",
        "Cimento queimado" => "Полированный бетон",
        "Mármore" => "Мрамор",
        "Carpete" => "Ковролин",
        "Grama" => "Трава",
        "Água (piscina)" => "Вода (бассейн)",
        "Deck de madeira" => "Деревянный настил",
        "Projeto recuperado desta sessão." => "Проект восстановлен из этого сеанса.",
        "No terminal:" => "В терминале:",
        "Os instaladores já registram sozinhos se o Claude Code estiver instalado." => {
            "Установщики регистрируют его сами, если установлен Claude Code."
        }
        "Configurações → Desenvolvedor → Editar configuração" => {
            "Настройки → Разработчик → Изменить конфигурацию"
        }
        "Precisa do Node.js instalado para a ponte mcp-remote. Reinicie o Claude Desktop." => {
            "Для моста mcp-remote нужен установленный Node.js. Перезапустите Claude Desktop."
        }
        "Os instaladores já registram sozinhos se o Codex estiver instalado." => {
            "Установщики регистрируют его сами, если установлен Codex."
        }
        "Depois abra o Gemini CLI e peça o projeto." => {
            "Затем откройте Gemini CLI и попросите что-нибудь сделать в проекте."
        }
        "Use no modo agente do Copilot." => "Используйте в режиме агента Copilot.",
        "Arquivo ~/.cursor/mcp.json" => "Файл ~/.cursor/mcp.json",
        "Reinicie o Cursor depois de salvar." => "Перезапустите Cursor после сохранения.",
        "Outro app" => "Другое приложение",
        "Nas configurações de MCP do app (Cline, Roo Code, Cherry Studio, LM Studio…)" => {
            "В настройках MCP приложения (Cline, Roo Code, Cherry Studio, LM Studio…)"
        }
        "O que importa é o app falar MCP: o modelo pode ser qualquer um." => {
            "Главное, чтобы приложение поддерживало MCP: модель может быть любой."
        }
        "agora" => "только что",
        "há {} s" => "{} с назад",
        "há {} min" => "{} мин назад",
        "há {} h" => "{} ч назад",
        "{} · {} chamadas" => "{} · вызовов: {}",
        "MCP · esperando sua IA" => "MCP · ожидание вашего ИИ",
        "IA: só no aplicativo" => "ИИ: только в приложении",
        "Conectar sua IA — clique para ver como" => "Подключить ИИ — нажмите, чтобы узнать как",
        "IA" => "ИИ",
        "{} conectado · {}" => "{} подключён · {}",
        "Nenhuma IA conectada ainda" => "ИИ пока не подключён",
        "Conectar sua IA…" => "Подключить ИИ…",
        "Copiar o endereço do MCP" => "Копировать адрес MCP",
        "Endereço copiado" => "Адрес скопирован",
        "Conectar sua IA" => "Подключить ИИ",
        "Agora" => "Сейчас",
        "Servidor MCP ligado" => "Сервер MCP включён",
        "No navegador o editor roda sozinho: o MCP vive no aplicativo do computador." => {
            "В браузере редактор работает автономно: MCP есть только в настольном приложении."
        }
        "O servidor está desligado (--no-server): reabra o aplicativo sem essa opção." => {
            "Сервер выключен (--no-server): перезапустите приложение без этого параметра."
        }
        "Nenhuma IA conectada ainda — siga os três passos abaixo." => {
            "ИИ пока не подключён — выполните три шага ниже."
        }
        "1. Escolha o aplicativo de IA que você usa" => {
            "1. Выберите приложение ИИ, которым пользуетесь"
        }
        "2. Cole isto onde ele pede" => "2. Вставьте это туда, где оно просит",
        "3. Peça alguma coisa" => "3. Попросите что-нибудь сделать",
        "Quantas paredes tem este projeto? Depois coloque uma janela de 120 cm na sala." => {
            "Сколько стен в этом проекте? Затем поставь окно 120 см в гостиной."
        }
        "Copiado" => "Скопировано",
        "Últimas chamadas" => "Последние вызовы",
        "Nada ainda. Assim que sua IA usar uma ferramenta, ela aparece aqui." => {
            "Пока ничего. Как только ИИ воспользуется инструментом, вызов появится здесь."
        }
        "Baixar o aplicativo" => "Скачать приложение",
        "{} conectado · {} chamadas · {}" => "{} подключён · вызовов: {} · {}",
        "{} conectou — sua IA já pode desenhar aqui" => {
            "{} подключён — теперь ИИ может чертить здесь"
        }
        "Registrar agora" => "Зарегистрировать сейчас",
        "Registrando…" => "Регистрация…",
        "Roda esse mesmo comando aqui, sem abrir o terminal." => {
            "Выполняет ту же команду отсюда, без терминала."
        }
        "Registrado no {} — agora é só pedir" => {
            "Зарегистрировано в {} — теперь просто попросите"
        }
        "Não deu para registrar: {}" => "Не удалось зарегистрировать: {}",
        "Ligar o MCP nesta aba" => "Включить MCP в этой вкладке",
        "Ligando…" => "Включение…",
        "Esta aba está no ar para a sua IA" => "Эта вкладка доступна для вашего ИИ",
        "Quem tiver o endereço abaixo pode editar este projeto: trate como senha." => {
            "Любой, у кого есть адрес ниже, может редактировать этот проект: храните его как пароль."
        }
        "Não deu para ligar: {}" => "Не удалось включить: {}",
        "Tentar de novo" => "Повторить попытку",
        "{} só no aplicativo do computador: aqui ele renderiza na CPU e travaria a aba" => {
            "{} — только в настольном приложении: здесь рендеринг идёт на CPU и вкладка зависнет"
        }
        "MCP desligado · ligar" => "MCP выключен · включить",
        "Desligar" => "Выключить",
        "o relay recusou esta aba — ligue de novo" => {
            "ретранслятор отклонил эту вкладку — включите снова"
        }
        "Conectado como {}" => "Вы вошли как {}",
        "Entrar para usar no Claude e no ChatGPT" => "Войти, чтобы использовать в Claude и ChatGPT",
        "Com uma conta, a sua IA chega nesta aba por um endereço fixo, sem colar nada." => {
            "С учётной записью ИИ попадает в эту вкладку по постоянному адресу, ничего вставлять не нужно."
        }
        "Fecha o endereço. A sua IA perde o acesso na hora; o projeto continua aqui." => {
            "Закрывает адрес. ИИ сразу теряет доступ; проект остаётся здесь."
        }
        "Conectar sua IA (no navegador, liga e desliga)" => {
            "Подключить ИИ (в браузере — включение и выключение)"
        }
        "3D" => "3D",
        "Catálogo · Planta · 3D (telas estreitas)" => "Каталог · План · 3D (узкие экраны)",
        "Disciplina, camadas e andares" => "Раздел, слои и этажи",
        "IA · esperando" => "ИИ · ожидание",
        "Conectar IA" => "Подключить ИИ",
        "{} conectado · {} chamadas" => "{} подключён · вызовов: {}",
        "Esperando a sua IA chegar" => "Ожидание подключения ИИ",
        "Ainda não dá para alcançar esta janela" => "К этому окну пока нельзя подключиться",
        "Escolha o aplicativo de IA que você usa" => "Выберите приложение ИИ, которым пользуетесь",
        "Cole isto onde ele pede" => "Вставьте это туда, где оно просит",
        "Peça alguma coisa" => "Попросите что-нибудь сделать",
        "o endereço guardado não vale mais — ligue de novo" => {
            "сохранённый адрес больше не действителен — включите снова"
        }
        "No ar, esperando a sua IA" => "В сети, ожидание ИИ",
        "Quem tiver esse endereço edita este projeto: trate como senha." => {
            "Любой, у кого есть этот адрес, может редактировать проект: храните его как пароль."
        }
        "Nenhuma marcenaria neste pavimento: crie armários (Planta → Armários na parede…) ou desenhe um grupo com chapas." => {
            "На этом этаже нет корпусной мебели: создайте шкафы (План → Шкафы у стены…) или нарисуйте группу из плит."
        }
        "CSV: a tabela para a planilha ou o serviço de corte. DXF e SVG: as peças dispostas nas chapas, para a seccionadora ou o CNC." => {
            "CSV — таблица для электронной таблицы или сервиса раскроя. DXF и SVG — детали, разложенные по листам, для форматно-раскроечного станка или ЧПУ."
        }
        "Referências brasileiras onde existe norma; áreas e janelas variam com o código de obras do município." => {
            "Бразильские нормы там, где они есть; требования к площадям и окнам зависят от местных строительных норм."
        }
        "Mede o trecho livre entre cantos, portas, janelas e eletrodomésticos e divide em módulos sem sobras; substitui os armários que já estão nessa parede." => {
            "Измеряет свободный участок между углами, дверями, окнами и бытовой техникой и делит его на модули без остатка; заменяет шкафы, уже стоящие у этой стены."
        }
        "Referências: NBR 9050, NBR 15575-1 e IBGE; áreas e janelas variam com o código de obras do município." => {
            "Нормы: NBR 9050, NBR 15575-1 и IBGE; требования к площадям и окнам зависят от местных строительных норм."
        }
        "Falhas e notas de uso vão para os desenvolvedores, sem o seu projeto, sem IP e sem nome da máquina." => {
            "Сбои и сведения об использовании отправляются разработчикам — без вашего проекта, без IP-адреса и без имени компьютера."
        }
        "As IAs que usam a ferramenta enviam sozinhas relatos de problemas e sugestões de melhoria, e eles chegam em grande número. Quero corrigir todos, mas me falta tempo e dinheiro para pagar as ferramentas de IA e os tokens que esse trabalho exige." => {
            "ИИ, которые пользуются программой, сами отправляют отчёты о проблемах и предложения по улучшению, и их приходит очень много. Я хочу исправить всё, но мне не хватает времени и денег на ИИ-инструменты и токены, которых требует эта работа."
        }
        "Também dá para ajudar com código: abra issues e pull requests no GitHub. Todos serão avaliados, e o que for aceito entra na próxima versão." => {
            "Помочь можно и кодом: создавайте issues и pull requests на GitHub. Все будут рассмотрены, а принятые войдут в следующую версию."
        }
        "Clique encadeia paredes · digite o comprimento + Enter · Shift desliga o ímã · duplo clique encerra" => {
            "Щелчок — стены цепочкой · введите длину + Enter · Shift отключает привязку · двойной щелчок — завершить"
        }
        "Clique início e fim, mova para afastar e clique · duplo clique numa parede cota a parede" => {
            "Щелчок в начале и в конце, сдвиньте и щёлкните · двойной щелчок по стене — размер стены"
        }
        "Clique os cantos e duplo clique fecha · duplo clique dentro de paredes detecta o cômodo" => {
            "Щёлкайте по углам, двойной щелчок замыкает · двойной щелчок внутри стен — распознать помещение"
        }
        "Clique os pontos e duplo clique encerra · na Elétrica/Hidráulica a linha vira eletroduto/tubulação" => {
            "Щёлкайте по точкам, двойной щелчок — завершить · в Электрике/Сантехнике линия становится кабель-каналом/трубой"
        }
        "Clique para posicionar · portas e janelas encaixam na parede mais próxima · Esc cancela" => {
            "Щелчок — разместить · двери и окна встают в ближайшую стену · Esc — отмена"
        }
        "Clique seleciona · Ctrl+clique soma · arraste move · alças editam · duplo clique modifica" => {
            "Щелчок — выделить · Ctrl+щелчок — добавить · перетаскивание — переместить · маркеры — править · двойной щелчок — изменить"
        }
        "Comece desenhando paredes (W), importe uma planta como imagem de fundo, ou peça para a IA via MCP." => {
            "Начните с рисования стен (W), импортируйте план как подложку или попросите ИИ через MCP."
        }
        "Imagem importada. Clique em dois pontos de medida conhecida para calibrar; arraste para posicionar." => {
            "Изображение импортировано. Щёлкните две точки с известным расстоянием для калибровки; перетащите, чтобы расположить."
        }
        "Visitante — arraste: olhar · W/A/S/D ou setas: andar · Scroll: avançar · Esc: visão aérea" => {
            "Посетитель — перетаскивание: осмотр · W/A/S/D или стрелки: ходьба · колесо мыши: вперёд · Esc: вид сверху"
        }
        "Arraste ou dois dedos: girar · Shift: mover · Pinça ou scroll: zoom · F: enquadrar" => {
            "Перетаскивание или два пальца: вращение · Shift: сдвиг · щипок или колесо мыши: масштаб · F: показать всё"
        }
        "O editor abre uma porta MCP: a sua IA desenha aqui dentro, em centímetros, e você vê acontecer." => {
            "Редактор открывает порт MCP: ИИ чертит прямо здесь, в сантиметрах, а вы видите это в реальном времени."
        }
        "Ligue e esta aba ganha um endereço que a sua IA alcança. O projeto não sai daqui: o servidor no meio só passa recados." => {
            "Включите — и вкладка получит адрес, доступный вашему ИИ. Проект остаётся здесь: сервер-посредник только передаёт сообщения."
        }
        "Com este endereço, o Claude, o ChatGPT e outras IAs chegam nesta aba entrando com a sua conta." => {
            "С этим адресом Claude, ChatGPT и другие ИИ подключаются к этой вкладке после входа в вашу учётную запись."
        }
        "o servidor que leva a sua IA até esta aba não respondeu — no aplicativo do computador o MCP não precisa dele" => {
            "сервер, который соединяет ИИ с этой вкладкой, не ответил — в настольном приложении MCP без него обходится"
        }
        // The Preferências window (its own pull request): ready for whichever lands second.
        "Preferências" => "Настройки",
        "Preferências…" => "Настройки…",
        "Relatórios" => "Отчёты",
        "NEWERA_LIBRARY e NEWERA_PLUGINS, ao abrir o programa, trocam essas pastas." => {
            "NEWERA_LIBRARY и NEWERA_PLUGINS при запуске программы заменяют эти папки."
        }
        "Instalações" => "Инженерные сети",
        "Quantitativos…" => "Ведомость объёмов…",
        "Papel de parede" => "Обои",
        "Nenhuma parede para revestir: marque os cômodos acima." => {
            "Нет стен для оклейки: отметьте помещения выше."
        }
        "Salvar plano de corte (CSV)" => "Сохранить план раскроя (CSV)",
        "Nenhum cômodo neste pavimento." => "На этом этаже нет помещений.",
        "Rolo" => "Рулон",
        "Estampa" => "Рисунок",
        "Sem encaixe" => "Без подгонки",
        "Encaixe reto" => "Прямая подгонка",
        "Encaixe desencontrado" => "Подгонка со смещением",
        "Rapport" => "Раппорт",
        "Sobra para corte" => "Припуск на обрезку",
        "Faixa livre sob o teto" => "Свободная полоса под потолком",
        "Rolos de reserva" => "Запасные рулоны",
        "Revestir atrás da marcenaria" => "Оклеивать за встроенной мебелью",
        "Revestir entre os armários da cozinha" => "Оклеивать между кухонными шкафами",
        "{} rolo|{} rolos" => "{} рулон|{} рулона|{} рулонов",
        "{} m² de parede, {} m² de papel, {}% de perda." => {
            "{} м² стен, {} м² обоев, {}% отходов."
        }
        "Sem perda nenhuma seriam {}." => "Совсем без отходов было бы {}.",
        "Parede curva não medida: {} em {}" => "Кривая стена не измерена: {} в {}",
        "Cômodo" => "Помещение",
        "Parede" => "Стена",
        "Faixas" => "Полосы",
        "Plano de corte" => "План раскроя",
        "Rolo {}: {} cm usados" => "Рулон {}: использовано {} см",
        "da sobra" => "из остатка",
        "Portas, janelas e marcenaria descontadas; os pedaços acima e abaixo das janelas saem das sobras dos rolos." => {
            "Двери, окна и встроенная мебель вычтены; куски над и под окнами берутся из остатков рулонов."
        }
        "Plano de corte salvo em {}" => "План раскроя сохранён в {}",
        "Parede norte" => "Северная стена",
        "Parede leste" => "Восточная стена",
        "Parede sul" => "Южная стена",
        "Parede oeste" => "Западная стена",
        // The stretch-ceiling tab.
        "Teto tensionado" => "Натяжной потолок",
        "Base com gancho para pendente ou plafon" => "Закладная с крюком под люстру или светильник",
        "Filme" => "Полотно",
        "Inserto de acabamento" => "Маскировочная вставка",
        "Fixações do perfil" => "Крепёж профиля",
        "Cantos internos" => "Внутренние углы",
        "Cantos externos" => "Внешние углы",
        "Passagens de tubo" => "Обводы труб",
        "Largura do filme" => "Ширина полотна",
        "Barra de perfil" => "Длина профиля",
        "Rebaixo mínimo" => "Минимальный отступ",
        "Nenhum teto para calcular: marque os cômodos acima." => {
            "Нет потолков для расчёта: отметьте помещения выше."
        }
        "Salvar lista de compras (CSV)" => "Сохранить список покупок (CSV)",
        "Perímetro" => "Периметр",
        "Panos de filme" => "Полотна",
        "Emendas" => "Швы",
        "Rebaixo" => "Отступ",
        "Altura final" => "Итоговая высота",
        "Plataformas para as luminárias" => "Закладные под светильники",
        "O rebaixo cresce onde há spots embutidos (7 cm) ou painéis (6 cm). Os panos seguem a direção com menos emendas." => {
            "Отступ больше там, где есть встроенные споты (7 см) или панели (6 см). Полотна идут в направлении с наименьшим числом швов."
        }
        "Anel Ø {} cm para spot" => "Кольцо Ø {} см под спот",
        "Base {}×{} cm para painel" => "Закладная {}×{} см под панель",
        "Barras de perfil de {} cm" => "Профиль по {} см",
        "{} m² de teto" => "{} м² потолка",
        "{} m² de filme, {} m de emendas, {} m de perfil e inserto." => {
            "{} м² полотна, {} м швов, {} м профиля и вставки."
        }
        "{} de {} cm (sem perda seriam {}), {} fixações, {} cantos internos e {} externos." => {
            "{} по {} см (без отходов было бы {}), {} креплений, {} внутренних углов и {} внешних."
        }
        "{}: teto inclinado, área medida na inclinação." => {
            "{}: наклонный потолок, площадь измерена по наклону."
        }
        "Lista salva em {}" => "Список сохранён в {}",
        "{} barra|{} barras" => "{} планка|{} планки|{} планок",
        "{} tubo atravessa o teto|{} tubos atravessam o teto" => {
            "{} труба проходит через потолок|{} трубы проходят через потолок|{} труб проходят через потолок"
        }
        // The tiles tab.
        "Pisos e azulejos" => "Плитка",
        "Nada para revestir: marque os cômodos e o piso ou as paredes acima." => {
            "Нечего облицовывать: отметьте помещения и пол или стены выше."
        }
        "m² por caixa" => "м² в коробке",
        "Azulejo" => "Настенная плитка",
        "Junta" => "Шов",
        "Paginação" => "Раскладка",
        "Reserva para quebras" => "Запас на бой",
        "Revestir sob e atrás da marcenaria" => "Облицовывать под и за встроенной мебелью",
        "Revestir sob e atrás da banheira" => "Облицовывать под и за ванной",
        "Impermeabilizar as áreas molhadas" => "Гидроизолировать мокрые зоны",
        "Superfície" => "Поверхность",
        "Peças inteiras" => "Целые плитки",
        "Recortes" => "Подрезка",
        "Recortes saem das sobras de outras peças quando cabem. Sem piso sob a banheira e a marcenaria, sem azulejo atrás da banheira abaixo da borda: lá vai só a impermeabilização." => {
            "Подрезка берётся из обрезков других плиток, если помещается. Под ванной и встроенной мебелью пола нет, за ванной ниже бортика плитки нет: там только гидроизоляция."
        }
        "Espaçadores" => "Крестики",
        "Impermeabilização" => "Гидроизоляция",
        "{}: {} m², {} inteiras e {} recortes: {} peças, {} com a reserva" => {
            "{}: {} м², {} целых и {} подрезанных: {} плиток, {} с запасом"
        }
        "Argamassa: {} ({} kg). Rejunte: {} ({} kg). Espaçadores: cerca de {}." => {
            "Клей: {} ({} кг). Затирка: {} ({} кг). Крестики: около {}."
        }
        "Impermeabilização: {} m²." => "Гидроизоляция: {} м².",
        "Caixas de {} m²" => "Коробки по {} м²",
        "Argamassa, sacos de {} kg" => "Клей, мешки по {} кг",
        "Rejunte, embalagens de {} kg" => "Затирка, упаковки по {} кг",
        "{} caixa|{} caixas" => "{} коробка|{} коробки|{} коробок",
        "{} saco|{} sacos" => "{} мешок|{} мешка|{} мешков",
        "{} embalagem|{} embalagens" => "{} упаковка|{} упаковки|{} упаковок",
        // The summary tab.
        "Resumo" => "Сводка",
        "Papel de parede, rolo de {} × {} cm" => "Обои, рулон {} × {} см",
        "Cada contagem segue as escolhas e os cômodos marcados na sua aba." => {
            "Каждый расчёт следует настройкам и помещениям, отмеченным на его вкладке."
        }
        "Salvar lista completa (CSV)" => "Сохранить полный список (CSV)",
        "Nada para comprar ainda: marque os cômodos nas abas." => {
            "Пока нечего покупать: отметьте помещения на вкладках."
        }
        // The masonry tab.
        "Alvenaria" => "Кладка",
        "Nenhuma parede para assentar." => "Нет стен для кладки.",
        "Argamassa de assentamento, saco de {} kg" => "Кладочный раствор, мешок {} кг",
        "Vergas e contravergas" => "Перемычки и подоконные балки",
        "Drywall" => "Гипсокартон",
        "Vidro" => "Стекло",
        "Madeira" => "Дерево",
        "Reboco das duas faces" => "Штукатурка с двух сторон",
        "Argamassa" => "Раствор",
        "Vergas passam do vão" => "Перемычки заходят за проём",
        "{} m² de alvenaria" => "{} м² кладки",
        "{}: {} m², {} peças." => "{}: {} м², {} шт.",
        "Argamassa: {} m³, {} kg, {} sacos de {} kg." => {
            "Раствор: {} м³, {} кг, {} мешков по {} кг."
        }
        "Vergas e contravergas: {} m em {} peças." => "Перемычки и подоконные балки: {} м, {} шт.",
        "Não assentadas: {} m² de {}." => "Не кладутся: {} м² — {}.",
        "Tijolo ou bloco" => "Кирпич или блок",
        "Peças" => "Шт.",
        "Paredes pela linha de centro e altura média, menos portas, janelas e vãos. * Parede sem tipo: tijolo cerâmico pela espessura do núcleo, sem o reboco. Vergas e contravergas passam do vão dos dois lados." => {
            "Стены по оси и средней высоте, минус двери, окна и проёмы. * Стена без типа: керамический кирпич по толщине ядра, без штукатурки. Перемычки и подоконные балки заходят за проём с обеих сторон."
        }
        // The screed and concrete tab.
        "Contrapiso e concreto" => "Стяжка и бетон",
        "Concreto" => "Бетон",
        "Lajes" => "Плиты перекрытия",
        "Pilares e sapatas" => "Колонны и фундаменты",
        "Vigas de concreto" => "Бетонные балки",
        "Contrapiso" => "Стяжка",
        "Mistura" => "Смесь",
        "Pronta em sacos" => "Готовая в мешках",
        "Cimento e areia na obra" => "Цемент и песок на объекте",
        "Consumo e saco" => "Расход и мешок",
        "Traço e saco de cimento" => "Пропорция и мешок цемента",
        "Tela no contrapiso" => "Сетка в стяжке",
        "Laje" => "Плита",
        "Viga" => "Балка",
        "Contrapiso pronto, saco de {} kg" => "Готовая стяжка, мешок {} кг",
        "Cimento, saco de {} kg" => "Цемент, мешок {} кг",
        "Areia" => "Песок",
        "Lona plástica" => "Плёнка",
        "Fita de borda" => "Демпферная лента",
        "Tela" => "Сетка",
        "Cimento para concreto, saco de {} kg" => "Цемент для бетона, мешок {} кг",
        "Areia para concreto" => "Песок для бетона",
        "Brita" => "Щебень",
        "Aço (estimativa)" => "Арматура (оценка)",
        "Contrapiso: {} m², {} m³" => "Стяжка: {} м², {} м³",
        "Mistura pronta: {} kg, {} sacos de {} kg." => "Готовая смесь: {} кг, {} мешков по {} кг.",
        "Cimento: {} kg, {} sacos de {} kg; areia: {} m³." => {
            "Цемент: {} кг, {} мешков по {} кг; песок: {} м³."
        }
        "Lona plástica: {} m². Fita de borda: {} m." => "Плёнка: {} м². Демпферная лента: {} м.",
        "Tela: {} m²." => "Сетка: {} м².",
        "Concreto: {} m³" => "Бетон: {} м³",
        "Elemento" => "Элемент",
        "Quantidade" => "Количество",
        "Volume" => "Объём",
        "Na obra (1:2:3): {} sacos de cimento de {} kg, {} m³ de areia, {} m³ de brita, {} l de água." => {
            "На объекте (1:2:3): {} мешков цемента по {} кг, {} м³ песка, {} м³ щебня, {} л воды."
        }
        "Aço: cerca de {} kg." => "Арматура: около {} кг.",
        "Contrapiso sobre o piso de cada cômodo dentro das paredes. Concreto das lajes de cada pavimento até a face externa das paredes, dos pilares e sapatas desenhados e, se marcadas, das vigas. O aço é a taxa usual de cada elemento: confirme com o projeto estrutural." => {
            "Стяжка по полу каждого помещения в пределах стен. Бетон плиты каждого этажа до наружной грани стен, нарисованных колонн и фундаментов и, если отмечено, балок. Арматура — обычная норма для каждого элемента: сверьте с конструктивным проектом."
        }
        // The paint tab.
        "Nada para pintar: marque os cômodos e as paredes ou os tetos acima." => {
            "Нечего красить: отметьте помещения и стены или потолки выше."
        }
        "demãos" => "слоя",
        "Tetos" => "Потолки",
        "Fundo preparador" => "Грунтовка",
        "Paredes a partir de" => "Стены от высоты",
        "Perda" => "Потери",
        "Pintar os requadros" => "Красить откосы",
        "Pintar atrás da marcenaria" => "Красить за встроенной мебелью",
        "{} m² de parede e {} m² de teto" => "{} м² стен и {} м² потолка",
        "Tinta de parede: {} l: {}." => "Краска для стен: {} л: {}.",
        "Tinta de teto: {} l: {}." => "Краска для потолка: {} л: {}.",
        "Fundo preparador: {} l: {}." => "Грунтовка: {} л: {}.",
        "Requadros" => "Откосы",
        "Portas, janelas, vãos e marcenaria descontados; os requadros das janelas do lado do cômodo somados. Paredes de banheiros e lavanderias ficam para o azulejo. As latas são a combinação que sobra menos." => {
            "Двери, окна, проёмы и встроенная мебель вычтены; откосы окон со стороны помещения добавлены. Стены ванных и прачечных остаются под плитку. Банки — набор с наименьшим остатком."
        }
        "Tinta de parede, lata de {} l" => "Краска для стен, банка {} л",
        "Tinta de teto, lata de {} l" => "Краска для потолка, банка {} л",
        "Fundo preparador, lata de {} l" => "Грунтовка, банка {} л",
        // The curtains tab.
        "Cortinas e persianas" => "Шторы и жалюзи",
        "Nenhuma janela nos cômodos marcados." => "В отмеченных помещениях нет окон.",
        "Varão de {} cm" => "Карниз {} см",
        "Suportes do varão" => "Кронштейны карниза",
        "Tecido da cortina" => "Ткань штор",
        "Voal" => "Тюль",
        "Fita franzidora" => "Шторная лента",
        "Ganchos" => "Крючки",
        "Persiana {} × {} cm" => "Жалюзи {} × {} см",
        "franzido" => "сборка",
        "Cortinas" => "Шторы",
        "Persianas" => "Жалюзи",
        "Varão" => "Карниз",
        "No teto" => "На потолке",
        "Acima da janela" => "Над окном",
        "passa" => "выступ",
        "Cortina até" => "Шторы до",
        "O piso" => "Пола",
        "Abaixo do peitoril" => "Ниже подоконника",
        "Persiana sobre o vão" => "Жалюзи заходят на проём",
        "{} janela|{} janelas" => "{} окно|{} окна|{} окон",
        "Varões: {}; {} suportes." => "Карнизы: {}; {} кронштейнов.",
        "Tecido: {} m de cortina, {} m de voal. Fita: {} m, {} ganchos." => {
            "Ткань: {} м штор, {} м тюля. Лента: {} м, {} крючков."
        }
        "Persianas: {}." => "Жалюзи: {}.",
        "Queda" => "Длина",
        "Cortina" => "Штора",
        "Persiana" => "Жалюзи",
        "O varão passa da janela dos dois lados, sem passar da parede. Tecido mais largo que a queda é cortado no comprimento, como o voal; o mais estreito, em panos da altura, com barra e bainha." => {
            "Карниз выходит за окно с обеих сторон, но не за стену. Ткань шире высоты кроится вдоль, как тюль; более узкая — полотнищами на высоту, с припусками на верх и низ."
        }
        // The door trim tab.
        "Guarnições e batentes" => "Наличники и доборы",
        "Nenhuma porta nos cômodos marcados." => "В отмеченных помещениях нет дверей.",
        "Canto da guarnição" => "Углы наличника",
        "Cortado a 45°" => "Запил под 45°",
        "Travessa sobre os montantes" => "Верхняя планка на стойках",
        "Recuo da guarnição" => "Отступ наличника",
        "Profundidade do batente" => "Глубина коробки",
        "Aumentos de batente" => "Доборы",
        "Incluir vãos sem porta" => "Также проёмы без двери",
        "{} porta|{} portas" => "{} дверь|{} двери|{} дверей",
        "Guarnições: {} de {} cm." => "Наличники: {} по {} см.",
        "Aumentos de batente de {} cm: {} de {} cm." => "Доборы {} см: {} по {} см.",
        "Peça de {} cm maior que a barra: compre barras mais longas." => {
            "Деталь {} см длиннее планки: купите планки длиннее."
        }
        "Vão" => "Проём",
        "Lados" => "Стороны",
        "Aumento" => "Добор",
        "Cada lado da parede com um cômodo desenhado leva guarnição; o aumento de batente cobre o que a parede tem além do batente." => {
            "Каждая сторона стены с нарисованным помещением получает наличник; добор закрывает то, на что стена толще коробки."
        }
        "Guarnições de {} cm" => "Наличники по {} см",
        "Aumentos de batente de {} × {} cm" => "Доборы {} × {} см",
        // The skirting tab.
        "Rodapé" => "Плинтус",
        "Nenhum rodapé para calcular: marque os cômodos acima." => {
            "Нет плинтуса для расчёта: отметьте помещения выше."
        }
        "Sistema" => "Система",
        "Com peças de encaixe" => "С фасонными элементами",
        "Cortado a 45° e colado" => "Запил под 45° и клей",
        "Barra de rodapé" => "Длина планки",
        "Altura e espessura" => "Высота и толщина",
        "Guarnição da porta" => "Наличник двери",
        "Passar atrás da marcenaria" => "Вести за встроенной мебелью",
        "{} m de rodapé" => "{} м плинтуса",
        "{} de {} cm (sem perda seriam {})." => "{} по {} см (без отходов было бы {}).",
        "Cantos internos: {}, externos: {}. Junções: {}, {} atrás de móveis." => {
            "Внутренние углы: {}, внешние: {}. Стыки: {}, {} за мебелью."
        }
        "Terminais: {} esquerdos e {} direitos. Fixações: {}." => {
            "Заглушки: {} левые и {} правые. Крепёж: {}."
        }
        "Tubos de cola: {}." => "Картриджи клея: {}.",
        "Portas" => "Двери",
        "Peças fixas" => "Встроенное",
        "Junções" => "Стыки",
        "O rodapé para nas guarnições das portas e nas peças fixas no piso (marcenaria, lava-louças, banheira, escada) e passa atrás dos móveis soltos, onde ficam as junções. Em vãos sem porta, contorna o requadro." => {
            "Плинтус останавливается у наличников дверей и у неподвижных элементов на полу (встроенная мебель, посудомойка, ванна, лестница) и проходит за отдельно стоящей мебелью, где прячутся стыки. В проёме без двери он обходит откосы."
        }
        "Barras de rodapé de {} cm" => "Планки плинтуса по {} см",
        "Conectores" => "Соединители",
        "Terminais esquerdos" => "Левые заглушки",
        "Terminais direitos" => "Правые заглушки",
        "Fixações" => "Крепёж",
        "Tubos de cola" => "Картриджи клея",
        // The camera control panel.
        "Alto" => "Высоко",
        "Altura do olho" => "Высота глаз",
        "Atualizar o ponto de vista com a câmera atual" => {
            "Обновить точку обзора по текущей камере"
        }
        "Atualizar {}" => "Обновить {}",
        "Avançar" => "Вперёд",
        "Controle de câmera" => "Управление камерой",
        "Descer {} cm" => "Вниз на {} см",
        "Direção ({})" => "Направление ({})",
        "Excluir ponto de vista salvo" => "Удалить сохранённую точку обзора",
        "Excluir {}" => "Удалить {}",
        "Nivelar (0°)" => "Выровнять (0°)",
        "Nome do ponto de vista…" => "Название точки обзора…",
        "Passe para o modo visitante para salvar a câmera" => {
            "Перейдите в режим посетителя, чтобы сохранить камеру"
        }
        "Pavimento e altura do olho" => "Этаж и высота глаз",
        "Pontos de vista salvos" => "Сохранённые точки обзора",
        "Posição, elevação e lente" => "Положение, высота и объектив",
        "Recuar" => "Назад",
        "Sentado" => "Сидя",
        "Subir {} cm" => "Вверх на {} см",
        "Térreo único (0.00 m)" => "Один этаж (0.00 м)",
        "cooktop" => "варочная панель",
        _ => return None,
    })
}
