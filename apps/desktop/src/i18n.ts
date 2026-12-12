/** Idiomas de interfaz implementados por la suite de escritorio. */
export type Locale = 'es' | 'en' | 'pt';
/** Diccionario cerrado: cada clave incluye español, inglés y portugués. */
export const strings = {
  installedNotice: [
    '{app} se instaló y verificó. Ya puedes abrirlo.',
    '{app} was installed and verified. You can now open it.',
    '{app} foi instalado e verificado. Você já pode abri-lo.'
  ],
  openingNotice: ['{app} se está abriendo.', '{app} is opening.', '{app} está abrindo.'],
  alreadyOpenNotice: ['{app} ya está abierto.', '{app} is already open.', '{app} já está aberto.'],
  privacy: ['Privacidad y red', 'Privacy and network', 'Privacidade e rede'],
  permissions: ['Permisos', 'Permissions', 'Permissões'],
  localOperation: ['Funcionamiento local', 'Local operation', 'Funcionamento local'],
  localOperationHelp: [
    'NB Hub funciona en tu equipo, sin telemetría. Cada aplicación conserva sus datos y sus reglas.',
    'NB Hub runs on your computer without telemetry. Each application retains its data and rules.',
    'O NB Hub funciona no seu computador, sem telemetria. Cada aplicativo mantém seus dados e regras.'
  ],
  networkLimits: [
    'Conexiones bajo tu control',
    'Connections under your control',
    'Conexões sob seu controle'
  ],
  networkLimitsHelp: [
    'El servicio local utiliza permisos explícitos. NB Mesh requiere activar la red local y confirmar ambos dispositivos. Las consultas de actualizaciones y las descargas acceden a la red solo cuando las solicitas. Los conectores remotos permanecen desconectados.',
    'The local service uses explicit permissions. NB Mesh requires enabling the local network and confirming both devices. Update checks and downloads access the network only when requested. Remote connectors remain disconnected.',
    'O serviço local usa permissões explícitas. O NB Mesh exige ativar a rede local e confirmar ambos os dispositivos. Consultas de atualizações e downloads acessam a rede somente quando solicitados. Os conectores remotos permanecem desconectados.'
  ],
  isolation: ['Aislamiento por aplicación', 'Application isolation', 'Isolamento por aplicativo'],
  isolationHelp: [
    'Los enlaces entre aplicaciones de NB Digital usan contratos autenticados. NB Hub no lee bases privadas de otras aplicaciones ni concede permisos por detectar una instalación.',
    'Links between NB Digital applications use authenticated contracts. NB Hub does not read other applications’ private databases or grant permissions merely by detecting an installation.',
    'Os vínculos entre aplicativos NB Digital usam contratos autenticados. O NB Hub não lê bancos privados de outros aplicativos nem concede permissões apenas por detectar uma instalação.'
  ],
  startView: ['Vista inicial', 'Start view', 'Visualização inicial'],
  lastView: ['Última vista utilizada', 'Last used view', 'Última visualização utilizada'],
  resources: ['Recursos', 'Resources', 'Recursos'],
  fontLicenses: ['Licencias de tipografías', 'Font licenses', 'Licenças das fontes'],
  notices: ['Notificaciones', 'Notifications', 'Notificações'],
  errors: ['Errores', 'Errors', 'Erros'],
  closeNotice: ['Cerrar aviso', 'Dismiss notification', 'Fechar aviso'],
  copied: ['Texto copiado', 'Text copied', 'Texto copiado'],
  copy: ['Copiar', 'Copy', 'Copiar'],
  copyFailed: [
    'No se pudo copiar el texto.',
    'Could not copy the text.',
    'Não foi possível copiar o texto.'
  ],
  license: ['Licencia', 'License', 'Licença'],
  licenseNotices: ['Avisos de terceros', 'Third-party notices', 'Avisos de terceiros'],
  profile: ['Tu perfil', 'Your profile', 'Seu perfil'],
  profileHelp: [
    'Se toma del sistema operativo; puedes personalizarlo o restaurarlo cuando quieras.',
    'Detected from your operating system; customize or restore it anytime.',
    'Obtido do seu sistema operacional; você pode personalizar ou restaurar quando quiser.'
  ],
  userName: ['Nombre visible', 'Display name', 'Nome de exibição'],
  userPhoto: ['Foto de perfil', 'Profile picture', 'Foto de perfil'],
  changePhoto: ['Cambiar foto', 'Change picture', 'Alterar foto'],
  restoreName: ['Restaurar nombre', 'Restore name', 'Restaurar nome'],
  restorePhoto: ['Restaurar foto', 'Restore picture', 'Restaurar foto'],
  profileSaved: ['Perfil actualizado.', 'Profile updated.', 'Perfil atualizado.'],
  aboutSummary: [
    'Centro local de aplicaciones y recursos de NB Digital. Funciona en tu equipo sin telemetría.',
    'Local hub for NB Digital applications and resources. Runs on your device without telemetry.',
    'Central local de aplicativos e recursos da NB Digital. Funciona no seu equipamento sem telemetria.'
  ],
  aboutFonts: [
    'Incluye cinco familias tipográficas locales con sus licencias completas.',
    'Includes five local font families with their complete licenses.',
    'Inclui cinco famílias tipográficas locais com suas licenças completas.'
  ],
  aboutThirdParty: [
    'Contiene los avisos legales de componentes de código abierto incluidos en este paquete.',
    'Contains legal notices for open-source components included in this package.',
    'Contém os avisos legais dos componentes de código aberto incluídos neste pacote.'
  ],
  viewFontLicenses: [
    'Ver licencias de tipografías',
    'View font licenses',
    'Ver licenças das fontes'
  ],
  viewThirdParty: ['Ver avisos de terceros', 'View third-party notices', 'Ver avisos de terceiros'],
  greetingMorning: ['Buenos días, {name}.', 'Good morning, {name}.', 'Bom dia, {name}.'],
  greetingAfternoon: ['Buenas tardes, {name}.', 'Good afternoon, {name}.', 'Boa tarde, {name}.'],
  greetingEvening: ['Buenas noches, {name}.', 'Good evening, {name}.', 'Boa noite, {name}.'],
  installTitle: ['Instalar {app}', 'Install {app}', 'Instalar {app}'],
  updateTitle: ['Actualizar {app}', 'Update {app}', 'Atualizar {app}'],
  removeTitle: ['Quitar copia de {app}', 'Remove copy of {app}', 'Remover cópia de {app}'],
  removeCopy: ['Quitar copia', 'Remove copy', 'Remover cópia'],
  removeHelp: [
    'Se quitarán únicamente los archivos de la copia administrada por NB Hub. Tus datos, preferencias y copias de seguridad se conservan.',
    'Only files belonging to the copy managed by NB Hub will be removed. Your data, preferences and backups are preserved.',
    'Somente os arquivos da cópia gerenciada pelo NB Hub serão removidos. Seus dados, preferências e backups serão preservados.'
  ],
  installHelp: [
    'Se descargará y verificará {app} {version}. NB Hub gestionará esta copia y sus actualizaciones. Las instalaciones existentes se conservan.',
    '{app} {version} will be downloaded and verified. NB Hub will manage this copy and its updates. Existing installations are preserved.',
    '{app} {version} será baixado e verificado. O NB Hub gerenciará esta cópia e suas atualizações. As instalações existentes serão preservadas.'
  ],

  apps: ['Aplicaciones', 'Applications', 'Aplicativos'],
  connections: ['Conexiones', 'Connections', 'Conexões'],
  settings: ['Ajustes', 'Settings', 'Configurações'],
  general: ['General', 'General', 'Geral'],
  controls: ['Atajos', 'Shortcuts', 'Atalhos'],
  lifecycle: ['Ventana y servicio', 'Window and service', 'Janela e serviço'],
  trayActive: ['Bandeja disponible', 'System tray available', 'Bandeja disponível'],
  trayMissing: ['Bandeja no disponible', 'System tray unavailable', 'Bandeja indisponível'],
  closeResident: [
    'Al cerrar la ventana, NB Hub permanece en la bandeja con el servicio local activo. La interfaz se libera y se vuelve a crear al abrir.',
    'Closing the window keeps NB Hub in the system tray with the local service active. The interface is released and recreated when opened.',
    'Ao fechar a janela, o NB Hub permanece na bandeja com o serviço local ativo. A interface é liberada e recriada ao abrir.'
  ],
  closeExit: [
    'Sin bandeja disponible, cerrar la ventana termina NB Hub y su servicio. Puedes volver a abrirlo desde el menú de aplicaciones.',
    'Without a system tray, closing the window quits NB Hub and its service. Reopen it from the applications menu.',
    'Sem bandeja disponível, fechar a janela encerra o NB Hub e seu serviço. Abra-o novamente pelo menu de aplicativos.'
  ],
  keepTray: [
    'Seguir en la bandeja al cerrar',
    'Stay in the tray when closing',
    'Ficar na bandeja ao fechar'
  ],
  closeQuitChosen: [
    'Cerrar la ventana termina NB Hub y su servicio local. Las otras aplicaciones siguen funcionando por su cuenta.',
    'Closing the window quits NB Hub and its local service. Other applications keep working on their own.',
    'Fechar a janela encerra o NB Hub e seu serviço local. Os outros aplicativos continuam funcionando sozinhos.'
  ],
  quitHub: ['Salir de NB Hub', 'Quit NB Hub', 'Sair do NB Hub'],
  quitHelp: [
    'Detiene el servicio local y sus enlaces. Las otras aplicaciones conservan su funcionamiento independiente.',
    'Stops the local service and its links. Other applications keep working independently.',
    'Encerra o serviço local e seus vínculos. Os outros aplicativos continuam funcionando de forma independente.'
  ],
  quitBusy: [
    'Hay una operación en curso. Espera a que termine e intenta salir de nuevo.',
    'An operation is in progress. Wait for it to finish and try quitting again.',
    'Há uma operação em andamento. Aguarde sua conclusão e tente sair novamente.'
  ],
  checking: ['Comprobando…', 'Checking…', 'Verificando…'],
  controlsHelp: [
    'Estos controles funcionan mientras la ventana está abierta. No capturan teclas de otras aplicaciones.',
    'These controls work while the window is open. They do not capture keys from other applications.',
    'Estes controles funcionam enquanto a janela está aberta. Não capturam teclas de outros aplicativos.'
  ],
  focusSearch: ['Enfocar la búsqueda global', 'Focus global search', 'Focar a busca global'],
  escapeFullscreen: [
    'Salir de pantalla completa cuando no hay un diálogo o menú abierto',
    'Leave full screen when no dialog or menu is open',
    'Sair da tela cheia quando não há diálogo ou menu aberto'
  ],
  appearance: ['Apariencia', 'Appearance', 'Aparência'],
  search: [
    'Buscar aplicaciones y acciones',
    'Search applications and actions',
    'Buscar aplicativos e ações'
  ],
  service: ['Servicio activo', 'Service active', 'Serviço ativo'],
  offline: ['Sin servicio', 'Service unavailable', 'Serviço indisponível'],
  refresh: ['Actualizar estado', 'Refresh status', 'Atualizar estado'],
  collapse: ['Contraer', 'Collapse', 'Recolher'],
  expand: ['Expandir barra lateral', 'Expand sidebar', 'Expandir barra lateral'],
  fullscreen: ['Pantalla completa', 'Full screen', 'Tela cheia'],
  exitFullscreen: ['Salir de pantalla completa', 'Exit full screen', 'Sair da tela cheia'],
  all: ['Todos', 'All', 'Todos'],
  allApps: ['Todas', 'All', 'Todos'],
  installed: ['Instaladas', 'Installed', 'Instalados'],
  library: [
    'Tus aplicaciones de NB Digital',
    'Your NB Digital applications',
    'Seus aplicativos NB Digital'
  ],
  instant: [
    'Los cambios se aplican y se conservan al instante.',
    'Changes apply and save immediately.',
    'As alterações são aplicadas e salvas imediatamente.'
  ],
  language: ['Idioma', 'Language', 'Idioma'],
  languageHelp: [
    'Cambia toda la interfaz al momento, sin reiniciar.',
    'Updates the entire interface immediately, without restarting.',
    'Altera toda a interface na hora, sem reiniciar.'
  ],
  designStyle: ['Lenguaje de diseño', 'Design language', 'Linguagem de design'],
  designStyleHelp: [
    'Cambia la estructura, los controles y la geometría sin alterar tus colores.',
    'Changes layout geometry and controls without altering your colors.',
    'Altera a estrutura, os controles e a geometria sem mudar suas cores.'
  ],
  styleMaterial: ['Tonal', 'Tonal', 'Tonal'],
  styleMaterialDesc: [
    'Píldoras, lienzo flotante y superficies tonales.',
    'Pills, floating canvas, and tonal surfaces.',
    'Pílulas, tela flutuante e superfícies tonais.'
  ],
  styleCupertino: ['Suave', 'Soft', 'Suave'],
  styleCupertinoDesc: [
    'Barra flotante, cápsulas suaves y tarjetas agrupadas.',
    'Floating sidebar, soft capsules, and grouped cards.',
    'Barra flutuante, cápsulas suaves e cartões agrupados.'
  ],
  styleFluent: ['Nítido', 'Crisp', 'Nítido'],
  styleFluentDesc: [
    'Fondo continuo, trazos rectos y barra de acento.',
    'Seamless canvas, crisp lines, and accent indicator.',
    'Fundo contínuo, traços retos e barra de destaque.'
  ],
  size: ['Tamaño de interfaz', 'Interface size', 'Tamanho da interface'],
  type: ['Tipografía', 'Typography', 'Tipografia'],
  themes: ['Temas', 'Themes', 'Temas'],
  personal: ['Estilos personales', 'Personal styles', 'Estilos pessoais'],
  system: ['Seguir el tema del sistema', 'Follow system theme', 'Seguir o tema do sistema'],
  systemHelp: [
    'Alterna entre los dos temas oficiales de NB Hub.',
    'Switches between the two official NB Hub themes.',
    'Alterna entre os dois temas oficiais do NB Hub.'
  ],
  contrast: ['Contraste alto', 'High contrast', 'Alto contraste'],
  contrastHelp: [
    'Refuerza contornos y estados de selección conservando los colores del tema.',
    'Strengthens outlines and selection while preserving theme colors.',
    'Reforça contornos e seleção preservando as cores do tema.'
  ],
  motion: ['Movimiento reducido', 'Reduced motion', 'Movimento reduzido'],
  motionHelp: [
    'Desactiva las transiciones. También se respeta la preferencia del sistema.',
    'Disables transitions. System preferences are also respected.',
    'Desativa transições. A preferência do sistema também é respeitada.'
  ],
  sample: [
    'Un espacio claro para tus ideas.',
    'A clear space for your ideas.',
    'Um espaço claro para suas ideias.'
  ],
  localFonts: [
    'Fuentes incluidas; funcionan sin conexión.',
    'Bundled fonts work offline.',
    'Fontes incluídas; funcionam offline.'
  ],
  updates: ['Actualizaciones', 'Updates', 'Atualizações'],
  about: ['Acerca de', 'About', 'Sobre'],
  storage: [
    'No se pudieron conservar los cambios. Se aplican durante esta sesión.',
    'Changes could not be saved. They apply for this session.',
    'Não foi possível salvar as alterações. Elas valem nesta sessão.'
  ],
  layout: ['Vista de aplicaciones', 'Application layout', 'Visualização dos aplicativos'],
  compact: ['Barra lateral compacta', 'Compact sidebar', 'Barra lateral compacta'],
  reset: [
    'Restablecer tamaño y tipografía',
    'Reset size and typography',
    'Redefinir tamanho e tipografia'
  ],
  noResults: [
    'No hay resultados para esta búsqueda.',
    'No results for this search.',
    'Nenhum resultado para esta busca.'
  ],
  clear: ['Limpiar búsqueda', 'Clear search', 'Limpar busca'],
  open: ['Abrir', 'Open', 'Abrir'],
  unavailable: ['No disponible', 'Unavailable', 'Indisponível'],
  installedOne: [
    'Instalada en este equipo',
    'Installed on this computer',
    'Instalado neste computador'
  ],
  absent: ['Sin instalar', 'Not installed', 'Não instalado'],
  music: ['Música', 'Music', 'Música'],
  reading: ['Lectura', 'Reading', 'Leitura'],
  care: ['Autocuidado', 'Self-care', 'Autocuidado'],
  navigation: ['Principal', 'Main', 'Principal'],
  navExplore: ['Explorar', 'Explore', 'Explorar'],
  navSystem: ['Sistema', 'System', 'Sistema'],
  skip: ['Saltar al contenido', 'Skip to content', 'Pular para o conteúdo'],
  close: ['Cerrar', 'Close', 'Fechar']
} as const;
/** Claves cerradas de traducción para la carcasa y los ajustes. */
export type Message = keyof typeof strings;
/** Resuelve una clave del idioma sin solicitar contenido externo. */
export function translate(locale: Locale, key: Message): string {
  return strings[key][locale === 'en' ? 1 : locale === 'pt' ? 2 : 0];
}
