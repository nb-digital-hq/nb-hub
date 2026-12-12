import type { Locale } from './i18n';
/** Mensajes operativos y nombres de temas, con traducciones completas. */
export const messages: Record<string, readonly [string, string]> = {
  'El cortafuegos permite NB Mesh.': [
    'The firewall allows NB Mesh.',
    'O firewall permite o NB Mesh.'
  ],
  'El cortafuegos bloquea la entrada a NB Mesh.': [
    'The firewall blocks inbound connections to NB Mesh.',
    'O firewall bloqueia conexões de entrada do NB Mesh.'
  ],
  'No se detectó un cortafuegos compatible activo.': [
    'No supported active firewall was detected.',
    'Nenhum firewall compatível ativo foi detectado.'
  ],
  'No se pudieron comprobar las reglas de NB Mesh.': [
    'Could not check NB Mesh firewall rules.',
    'Não foi possível verificar as regras do NB Mesh.'
  ],
  'Comprobando permisos de red…': [
    'Checking network permissions…',
    'Verificando permissões de rede…'
  ],
  'Permitir NB Mesh en el cortafuegos': [
    'Allow NB Mesh through the firewall',
    'Permitir NB Mesh no firewall'
  ],
  'No se aplicó el permiso de cortafuegos.': [
    'The firewall permission was not applied.',
    'A permissão do firewall não foi aplicada.'
  ],

  Música: ['Music', 'Música'],
  Lectura: ['Reading', 'Leitura'],
  Autocuidado: ['Self-care', 'Autocuidado'],
  'Información de actualizaciones comprobada.': [
    'Update information checked.',
    'Informações de atualizações verificadas.'
  ],
  'Se quitó la copia administrada. Tus datos se conservan.': [
    'The managed copy was removed. Your data is preserved.',
    'A cópia gerenciada foi removida. Seus dados foram preservados.'
  ],
  'Descarga en pausa. Puedes continuar después.': [
    'Download paused. You can resume later.',
    'Download pausado. Você pode continuar depois.'
  ],
  'La descarga ya terminó.': ['The download has already finished.', 'O download já terminou.'],
  'Descarga retirada. Puedes descargar una copia nueva.': [
    'Download removed. You can download a new copy.',
    'Download removido. Você pode baixar uma nova cópia.'
  ],
  'Preparación descartada. Puedes iniciar otra descarga.': [
    'Preparation discarded. You can start another download.',
    'Preparação descartada. Você pode iniciar outro download.'
  ],
  'Instalación vinculada. Ya puedes abrirla.': [
    'Installation linked. You can now open it.',
    'Instalação vinculada. Você já pode abri-la.'
  ],
  'Conexión cancelada.': ['Connection cancelled.', 'Conexão cancelada.'],
  'se está abriendo.': ['is opening.', 'está abrindo.'],
  'ya está abierto.': ['is already open.', 'já está aberto.'],
  'Aplicación vinculada a este equipo.': [
    'Application linked to this computer.',
    'Aplicativo vinculado a este computador.'
  ],
  'NB Sound conectado. El ajuste se confirma en tu aplicación.': [
    'NB Sound connected. The setting is confirmed in your application.',
    'NB Sound conectado. A configuração é confirmada no seu aplicativo.'
  ],
  'Las aplicaciones conectadas comparten funciones autorizadas.': [
    'Connected applications share authorized features.',
    'Os aplicativos conectados compartilham funções autorizadas.'
  ],
  'NB SelfCare conectado. El ajuste se confirma en tu aplicación.': [
    'NB SelfCare connected. The setting is confirmed in your application.',
    'NB SelfCare conectado. A configuração é confirmada no seu aplicativo.'
  ],
  'Enlace desconectado. NB SelfCare sigue funcionando.': [
    'Link disconnected. NB SelfCare continues working.',
    'Vínculo desconectado. O NB SelfCare continua funcionando.'
  ],
  'El ajuste cambió desde NB SelfCare. Se muestra su estado actual.': [
    'The setting changed in NB SelfCare. Its current state is shown.',
    'A configuração mudou no NB SelfCare. Seu estado atual é exibido.'
  ],
  'Frecuencia guardada en NB SelfCare.': [
    'Frequency saved in NB SelfCare.',
    'Frequência salva no NB SelfCare.'
  ],
  'Conectando con NB SelfCare': ['Connecting to NB SelfCare', 'Conectando ao NB SelfCare'],
  'No se pudo confirmar la frecuencia en NB SelfCare.': [
    'The frequency could not be confirmed in NB SelfCare.',
    'Não foi possível confirmar a frequência no NB SelfCare.'
  ],
  'Conectar NB SelfCare': ['Connect NB SelfCare', 'Conectar NB SelfCare'],
  'NB SelfCare compartirá la frecuencia de sus copias de seguridad. Si está cerrado, se abrirá.': [
    'NB SelfCare will share its backup frequency. If it is closed, it will open.',
    'O NB SelfCare compartilhará a frequência dos backups. Se estiver fechado, será aberto.'
  ],
  'Requiere una versión compatible de NB SelfCare. Si NB SelfCare pide confirmación en su ventana, podrá recordar tu autorización. Puedes revocarla allí, en Ajustes → NB Hub. Desconectar mantiene NB SelfCare abierto y conserva los permisos recordados.':
    [
      'Requires a compatible NB SelfCare version. NB SelfCare may ask for confirmation and remember your authorization. You can revoke it in NB SelfCare Settings → NB Hub. Disconnecting keeps NB SelfCare open and preserves remembered permissions.',
      'Requer uma versão compatível do NB SelfCare. O NB SelfCare pode pedir confirmação e lembrar sua autorização. Você pode revogá-la em Configurações → NB Hub do NB SelfCare. Desconectar mantém o NB SelfCare aberto e preserva as permissões lembradas.'
    ],
  'Recibir los cambios realizados desde NB SelfCare': [
    'Receive changes made in NB SelfCare',
    'Receber alterações feitas no NB SelfCare'
  ],
  'Autorización recordada · Abre NB SelfCare para sincronizar': [
    'Authorization remembered · Open NB SelfCare to sync',
    'Autorização lembrada · Abra o NB SelfCare para sincronizar'
  ],
  'Autorización revocada en NB SelfCare': [
    'Authorization revoked in NB SelfCare',
    'Autorização revogada no NB SelfCare'
  ],
  'Abrir NB SelfCare': ['Open NB SelfCare', 'Abrir o NB SelfCare'],
  'NB Books conectado. El ajuste se confirma en tu aplicación.': [
    'NB Books connected. The setting is confirmed in your application.',
    'NB Books conectado. A configuração é confirmada no seu aplicativo.'
  ],
  'Enlace desconectado. NB Sound sigue funcionando.': [
    'Link disconnected. NB Sound continues working.',
    'Vínculo desconectado. O NB Sound continua funcionando.'
  ],
  'Enlace desconectado. NB Books sigue funcionando.': [
    'Link disconnected. NB Books continues working.',
    'Vínculo desconectado. O NB Books continua funcionando.'
  ],
  'El ajuste cambió desde NB Sound. Se muestra su estado actual.': [
    'The setting changed in NB Sound. Its current state is shown.',
    'A configuração mudou no NB Sound. Seu estado atual é exibido.'
  ],
  'El ajuste cambió desde NB Books. Se muestra su estado actual.': [
    'The setting changed in NB Books. Its current state is shown.',
    'A configuração mudou no NB Books. Seu estado atual é exibido.'
  ],
  'Frecuencia guardada en NB Sound.': [
    'Frequency saved in NB Sound.',
    'Frequência salva no NB Sound.'
  ],
  'Frecuencia guardada en NB Books.': [
    'Frequency saved in NB Books.',
    'Frequência salva no NB Books.'
  ],
  'No se pudo aplicar la apariencia. Inténtalo de nuevo.': [
    'Could not apply appearance. Try again.',
    'Não foi possível aplicar a aparência. Tente novamente.'
  ],
  'No se pudo aplicar la escala de la interfaz.': [
    'Could not apply the interface scale.',
    'Não foi possível aplicar a escala da interface.'
  ],
  'No se pudo actualizar la detección.': [
    'Could not refresh discovery.',
    'Não foi possível atualizar a detecção.'
  ],
  'No se pudo cambiar el modo de pantalla.': [
    'Could not change the screen mode.',
    'Não foi possível alterar o modo da tela.'
  ],
  'Vista de aplicaciones': ['Application layout', 'Visualização dos aplicativos'],
  'Aplicaciones de NB Digital': ['NB Digital applications', 'Aplicativos NB Digital'],
  Próxima: ['Upcoming', 'Em breve'],
  'No se pudo consultar el canal de NB Hub. Si la publicación es privada, puedes descargar el paquete desde tu cuenta y elegir su catálogo de actualización.':
    [
      'Could not check the NB Hub channel. If the release is private, download the package from your account and choose its update catalog.',
      'Não foi possível consultar o canal do NB Hub. Se a publicação for privada, baixe o pacote pela sua conta e escolha seu catálogo de atualização.'
    ],
  'El paquete no supera la verificación de firma o no corresponde a la versión anunciada. No se instaló.':
    [
      'The package failed signature verification or does not match the announced version. It was not installed.',
      'O pacote falhou na verificação de assinatura ou não corresponde à versão anunciada. Não foi instalado.'
    ],
  'Esta compilación no proviene de un formato instalable compatible con la autoactualización.': [
    'This build does not use an installable format that supports automatic updates.',
    'Esta compilação não usa um formato instalável compatível com atualização automática.'
  ],
  'Ese paquete no es más reciente que la versión actual.': [
    'That package is not newer than the current version.',
    'Esse pacote não é mais recente que a versão atual.'
  ],
  'No se pudo leer el paquete. El catálogo y el instalador deben estar en la misma carpeta.': [
    'Could not read the package. The catalog and installer must be in the same folder.',
    'Não foi possível ler o pacote. O catálogo e o instalador devem estar na mesma pasta.'
  ],
  'El catálogo no es válido o no incluye un paquete compatible con este equipo.': [
    'The catalog is invalid or has no package compatible with this computer.',
    'O catálogo é inválido ou não inclui um pacote compatível com este computador.'
  ],
  'El catálogo anuncia una descarga ajena al canal oficial de NB Hub.': [
    'The catalog lists a download outside the official NB Hub channel.',
    'O catálogo anuncia um download fora do canal oficial do NB Hub.'
  ],
  'La descarga supera el tamaño permitido. No se instaló.': [
    'The download exceeds the size limit. It was not installed.',
    'O download excede o tamanho permitido. Não foi instalado.'
  ],
  'Hay otra operación en curso. Espera a que termine.': [
    'Another operation is in progress. Wait for it to finish.',
    'Há outra operação em andamento. Aguarde sua conclusão.'
  ],
  'No se pudo detener el servicio local con seguridad. No se inició la instalación.': [
    'Could not safely stop the local service. Installation did not start.',
    'Não foi possível parar o serviço local com segurança. A instalação não foi iniciada.'
  ],
  'No se pudo completar la instalación. Revisa los permisos del sistema antes de volver a intentarlo.':
    [
      'Could not complete installation. Check system permissions before trying again.',
      'Não foi possível concluir a instalação. Verifique as permissões do sistema antes de tentar novamente.'
    ],
  'No se pudo completar la actualización de NB Hub.': [
    'Could not complete the NB Hub update.',
    'Não foi possível concluir a atualização do NB Hub.'
  ],
  'No se pudo consultar el estado de NB Hub.': [
    'Could not check NB Hub status.',
    'Não foi possível consultar o estado do NB Hub.'
  ],
  'La frase no es una Llave Soberana BIP-39 válida de 12 o 24 palabras.': [
    'The phrase is not a valid 12 or 24 word BIP-39 Sovereign Key.',
    'A frase não é uma Chave Soberana BIP-39 válida de 12 ou 24 palavras.'
  ],
  'No se pudo autenticar el respaldo: revisa la llave y la integridad del archivo.': [
    'Could not authenticate the backup: check the key and file integrity.',
    'Não foi possível autenticar o backup: verifique a chave e a integridade do arquivo.'
  ],
  'La frase de confirmación no coincide.': [
    'The confirmation phrase does not match.',
    'A frase de confirmação não corresponde.'
  ],
  'La firma o la clave editorial del catálogo no son válidas.': [
    'The catalog signature or publisher key is invalid.',
    'A assinatura ou a chave editorial do catálogo é inválida.'
  ],
  'Se rechazó un cambio de identidad del catálogo o de un modelo.': [
    'A change to the catalog or model identity was rejected.',
    'Uma alteração de identidade do catálogo ou de um modelo foi rejeitada.'
  ],
  'No hay suficiente espacio libre para el modelo.': [
    'There is not enough free space for the model.',
    'Não há espaço livre suficiente para o modelo.'
  ],
  'El recurso está en uso. Espera antes de retirarlo.': [
    'The resource is in use. Wait before removing it.',
    'O recurso está em uso. Aguarde antes de removê-lo.'
  ],
  'El token debe contener 16 dígitos; su validez remota no se comprueba en esta versión.': [
    'The token must contain 16 digits; remote validity is not checked in this version.',
    'O token deve conter 16 dígitos; a validade remota não é verificada nesta versão.'
  ],
  'El destino ya existe. Elige un archivo nuevo.': [
    'The destination already exists. Choose a new file.',
    'O destino já existe. Escolha um novo arquivo.'
  ],
  'Retira primero la custodia existente antes de configurar otra llave.': [
    'Remove existing custody before setting up another key.',
    'Remova a custódia existente antes de configurar outra chave.'
  ],
  'No se pudo acceder al llavero nativo.': [
    'Could not access the native keychain.',
    'Não foi possível acessar o chaveiro nativo.'
  ],
  'No se pudo completar la operación. Revisa el archivo y vuelve a intentarlo.': [
    'Could not complete the operation. Check the file and try again.',
    'Não foi possível concluir a operação. Verifique o arquivo e tente novamente.'
  ],
  'La lista de instalaciones cambió. Revisa la selección y vuelve a intentarlo.': [
    'The installation list changed. Review your selection and try again.',
    'A lista de instalações mudou. Revise a seleção e tente novamente.'
  ],
  'La aplicación o su capacidad no está disponible.': [
    'The application or its capability is unavailable.',
    'O aplicativo ou sua capacidade não está disponível.'
  ],
  'Esta aplicación todavía no admite escritorio.': [
    'This application does not support desktop yet.',
    'Este aplicativo ainda não oferece suporte a desktop.'
  ],
  'Selecciona un ejecutable válido para tu equipo.': [
    'Select an executable compatible with your computer.',
    'Selecione um executável compatível com seu computador.'
  ],
  'No se pudo abrir la aplicación. Revisa el archivo seleccionado.': [
    'Could not open the application. Check the selected file.',
    'Não foi possível abrir o aplicativo. Verifique o arquivo selecionado.'
  ],
  'La instancia abierta no ofrece un enlace compatible. Actualiza NB Sound o ciérralo para iniciarlo desde NB Hub.':
    [
      'The open instance does not offer a compatible link. Update NB Sound or close it to start it from NB Hub.',
      'A instância aberta não oferece um vínculo compatível. Atualize o NB Sound ou feche-o para iniciá-lo pelo NB Hub.'
    ],
  'La instancia abierta no ofrece un enlace compatible. Actualiza la aplicación o ciérralo para iniciarlo desde NB Hub.':
    [
      'The open instance does not offer a compatible link. Update the application or close it to start it from NB Hub.',
      'A instância aberta não oferece um vínculo compatível. Atualize o aplicativo ou feche-o para iniciá-lo pelo NB Hub.'
    ],
  'La instancia abierta no ofrece un enlace compatible. Actualiza la aplicación o ciérrala para iniciarla desde NB Hub.':
    [
      'The open instance does not offer a compatible link. Update the application or close it to start it from NB Hub.',
      'A instância aberta não oferece um vínculo compatível. Atualize o aplicativo ou feche-o para iniciá-lo pelo NB Hub.'
    ],
  'No se pudo confirmar el enlace. Revisa que NB Sound esté actualizado y haya terminado de abrir. Puedes seguir usándolo por separado.':
    [
      'Could not confirm the link. Check that NB Sound is up to date and has finished opening. You can continue using it independently.',
      'Não foi possível confirmar o vínculo. Verifique se o NB Sound está atualizado e terminou de abrir. Você pode continuar usando-o de forma independente.'
    ],
  'No se pudo confirmar el enlace. Revisa que la aplicación esté actualizada y haya terminado de abrir. Puedes seguir usándola por separado.':
    [
      'Could not confirm the link. Check that the application is up to date and has finished opening. You can continue using it independently.',
      'Não foi possível confirmar o vínculo. Verifique se o aplicativo está atualizado e terminou de abrir. Você pode continuar usando-o de forma independente.'
    ],
  'El servicio local no está disponible. Reinicia NB Hub para reconectar.': [
    'The local service is unavailable. Restart NB Hub to reconnect.',
    'O serviço local não está disponível. Reinicie o NB Hub para reconectar.'
  ],
  'No se pudo guardar la selección de aplicación.': [
    'Could not save the application selection.',
    'Não foi possível salvar a seleção do aplicativo.'
  ],
  'Esta operación necesita tu autorización.': [
    'This operation requires your authorization.',
    'Esta operação precisa da sua autorização.'
  ],
  'No se autorizó el enlace desde NB Sound. Puedes volver a solicitarlo.': [
    'The link was not authorized in NB Sound. You can request it again.',
    'O vínculo não foi autorizado no NB Sound. Você pode solicitá-lo novamente.'
  ],
  'No se autorizó el enlace desde la aplicación. Puedes volver a solicitarlo.': [
    'The link was not authorized in the application. You can request it again.',
    'O vínculo não foi autorizado no aplicativo. Você pode solicitá-lo novamente.'
  ],
  'NB Sound revocó esta autorización. En NB Sound, abre Ajustes → NB Hub y permite nuevas solicitudes para volver a conectar.':
    [
      'NB Sound revoked this authorization. In NB Sound, open Settings → NB Hub and allow new requests to reconnect.',
      'O NB Sound revogou esta autorização. No NB Sound, abra Configurações → NB Hub e permita novas solicitações para reconectar.'
    ],
  'La aplicación revocó esta autorización. Abre Ajustes → NB Hub en esa aplicación y permite nuevas solicitudes para volver a conectar.':
    [
      'The application revoked this authorization. Open Settings → NB Hub in that application and allow new requests to reconnect.',
      'O aplicativo revogou esta autorização. Abra Configurações → NB Hub nesse aplicativo e permita novas solicitações para reconectar.'
    ],
  'La solicitud de conexión caducó. Puedes volver a intentarlo.': [
    'The connection request expired. You can try again.',
    'A solicitação de conexão expirou. Você pode tentar novamente.'
  ],
  'No se pudo acceder a la identidad local de NB Hub. Desbloquea el llavero del sistema y vuelve a intentarlo.':
    [
      'Could not access the local NB Hub identity. Unlock the system keychain and try again.',
      'Não foi possível acessar a identidade local do NB Hub. Desbloqueie o chaveiro do sistema e tente novamente.'
    ],
  'No se pudo recuperar la descarga pendiente. Puedes descartarla e iniciar otra.': [
    'Could not recover the pending download. You can discard it and start another.',
    'Não foi possível recuperar o download pendente. Você pode descartá-lo e iniciar outro.'
  ],
  'No se pudo verificar la información de actualización. Tu copia de NB Sound se conserva.': [
    'Could not verify update information. Your NB Sound copy is preserved.',
    'Não foi possível verificar as informações de atualização. Sua cópia do NB Sound foi preservada.'
  ],
  'No se pudo obtener información vigente. Vuelve a comprobar las actualizaciones.': [
    'Could not obtain current information. Check for updates again.',
    'Não foi possível obter informações atuais. Verifique as atualizações novamente.'
  ],
  'La información recibida es anterior a la ya confirmada. Tu copia de NB Sound se conserva.': [
    'The received information is older than the confirmed information. Your NB Sound copy is preserved.',
    'As informações recebidas são anteriores às já confirmadas. Sua cópia do NB Sound foi preservada.'
  ],
  'No se pudo guardar el catálogo de actualizaciones. Tu copia de NB Sound se conserva.': [
    'Could not save the update catalog. Your NB Sound copy is preserved.',
    'Não foi possível salvar o catálogo de atualizações. Sua cópia do NB Sound foi preservada.'
  ],
  'La consulta de actualizaciones todavía no está disponible en este equipo.': [
    'Update checks are not yet available on this computer.',
    'A consulta de atualizações ainda não está disponível neste computador.'
  ],
  'No se pudo completar la operación en disco. Revisa el espacio disponible y vuelve a intentarlo.':
    [
      'Could not complete the disk operation. Check available space and try again.',
      'Não foi possível concluir a operação em disco. Verifique o espaço disponível e tente novamente.'
    ],
  'El almacenamiento de la aplicación no cumple los permisos necesarios.': [
    'Application storage does not meet the required permissions.',
    'O armazenamento do aplicativo não possui as permissões necessárias.'
  ],
  'No se pudo completar la descarga. Puedes reanudarla cuando vuelva la conexión.': [
    'Could not complete the download. You can resume when the connection returns.',
    'Não foi possível concluir o download. Você pode retomá-lo quando a conexão voltar.'
  ],
  'El servidor no devolvió el paquete esperado. No se ha instalado nada.': [
    'The server did not return the expected package. Nothing was installed.',
    'O servidor não retornou o pacote esperado. Nada foi instalado.'
  ],
  'El paquete está dañado o su firma no coincide. No se ha instalado.': [
    'The package is damaged or its signature does not match. It was not installed.',
    'O pacote está danificado ou sua assinatura não corresponde. Não foi instalado.'
  ],
  'No se pudo completar la operación. Revisa su estado antes de intentarlo de nuevo.': [
    'Could not complete the operation. Check its status before trying again.',
    'Não foi possível concluir a operação. Verifique seu estado antes de tentar novamente.'
  ],
  'Todavía no hay un paquete compatible para instalar desde NB Hub en este equipo.': [
    'There is no compatible package to install from NB Hub on this computer yet.',
    'Ainda não há um pacote compatível para instalar pelo NB Hub neste computador.'
  ],
  'Cierra NB Sound antes de actualizar o quitar su copia administrada.': [
    'Close NB Sound before updating or removing its managed copy.',
    'Feche o NB Sound antes de atualizar ou remover sua cópia gerenciada.'
  ],
  'No se pudo verificar el registro de la instalación. No se han sustituido sus archivos.': [
    'Could not verify the installation record. Its files have not been replaced.',
    'Não foi possível verificar o registro da instalação. Seus arquivos não foram substituídos.'
  ],
  'Esta versión es anterior a la instalada. Volver de versión podría afectar a tus datos.': [
    'This version is older than the installed version. Downgrading could affect your data.',
    'Esta versão é anterior à instalada. Voltar de versão pode afetar seus dados.'
  ],
  'El contenido del paquete no es seguro para instalar. Se ha conservado la instalación anterior.':
    [
      'The package contents are unsafe to install. The previous installation was preserved.',
      'O conteúdo do pacote não é seguro para instalar. A instalação anterior foi preservada.'
    ],
  'No se pudo completar la acción. Inténtalo de nuevo.': [
    'Could not complete the action. Try again.',
    'Não foi possível concluir a ação. Tente novamente.'
  ],

  'Frecuencia de copias': ['Backup frequency', 'Frequência dos backups'],
  'Descarga de NB Hub': ['NB Hub download', 'Download do NB Hub'],
  'Forja Nocturna': ['Night Forge', 'Forja Noturna'],
  'Arcilla Nocturna': ['Night Clay', 'Argila Noturna'],
  'Carbono Frío': ['Cold Carbon', 'Carbono Frio'],
  'Titanio Industrial': ['Industrial Titanium', 'Titânio Industrial'],
  'Cobre Oxidado': ['Oxidized Copper', 'Cobre Oxidado'],
  'Terracota Solar': ['Solar Terracotta', 'Terracota Solar'],
  'Arcilla Cálida': ['Warm Clay', 'Argila Quente'],
  'Marfil Grafito': ['Ivory Graphite', 'Marfim Grafite'],
  'Piedra Arena': ['Sandstone', 'Arenito'],
  'Blanco Editorial': ['Editorial White', 'Branco Editorial'],
  Gabinete: ['Cabinet', 'Gabinete'],
  'Oro Negro': ['Black Gold', 'Ouro Negro'],
  'Café Nocturno': ['Night Coffee', 'Café Noturno'],
  'Tinta Nocturna': ['Night Ink', 'Tinta Noturna'],
  Vigilia: ['Vigil', 'Vigília'],
  'Marfil Dorado': ['Golden Ivory', 'Marfim Dourado'],
  'Sepia Imperial': ['Imperial Sepia', 'Sépia Imperial'],
  Pergamino: ['Parchment', 'Pergaminho'],
  'Papel Claro': ['Light Paper', 'Papel Claro'],
  'Papel Sepia': ['Sepia Paper', 'Papel Sépia'],
  'Pulso Nocturno': ['Night Pulse', 'Pulso Noturno'],
  'Esmeralda Nocturna': ['Night Emerald', 'Esmeralda Noturna'],
  'Bosque Boreal': ['Boreal Forest', 'Floresta Boreal'],
  'Amatista Zen': ['Zen Amethyst', 'Ametista Zen'],
  'Coral Abisal': ['Abyssal Coral', 'Coral Abissal'],
  'Lino Carmesí': ['Crimson Linen', 'Linho Carmesim'],
  'Salvia y Lino': ['Sage and Linen', 'Sálvia e Linho'],
  'Menta Cristalina': ['Crystal Mint', 'Menta Cristalina'],
  'Lavanda Calma': ['Calm Lavender', 'Lavanda Calma'],
  'Coral Amanecer': ['Coral Sunrise', 'Coral Amanhecer'],
  'Terciopelo Borgoña': ['Burgundy Velvet', 'Veludo Borgonha'],
  'Carmesí Nocturno': ['Night Crimson', 'Carmesim Noturno'],
  'Crepúsculo Violeta': ['Violet Dusk', 'Crepúsculo Violeta'],
  'Aurora Boreal': ['Northern Lights', 'Aurora Boreal'],
  'Océano Abisal': ['Abyssal Ocean', 'Oceano Abissal'],
  'Marfil Borgoña': ['Burgundy Ivory', 'Marfim Borgonha'],
  'Rosa Polar': ['Polar Pink', 'Rosa Polar'],
  'Glaciar Azul': ['Blue Glacier', 'Geleira Azul'],
  'Menta Fresh': ['Fresh Mint', 'Menta Fresca'],
  'Cielo Coral': ['Coral Sky', 'Céu Coral'],
  'Bóveda Esmeralda': ['Emerald Vault', 'Cofre Esmeralda'],
  'Jade Nocturno': ['Night Jade', 'Jade Noturno'],
  'Oro Líquido': ['Liquid Gold', 'Ouro Líquido'],
  'Acero Azul': ['Blue Steel', 'Aço Azul'],
  'Bronce Antiguo': ['Antique Bronze', 'Bronze Antigo'],
  'Papel Moneda': ['Paper Money', 'Papel Moeda'],
  'Lino Oliva': ['Olive Linen', 'Linho Oliva'],
  'Banca Clara': ['Light Banking', 'Banco Claro'],
  'Arena Fiscal': ['Fiscal Sand', 'Areia Fiscal'],
  'Perla Neutra': ['Neutral Pearl', 'Pérola Neutra'],
  'Tinta Zafiro': ['Sapphire Ink', 'Tinta Safira'],
  'Cobalto Nocturno': ['Night Cobalt', 'Cobalto Noturno'],
  'Medianoche Azul': ['Midnight Blue', 'Azul Meia-noite'],
  'Zafiro Profundo': ['Deep Sapphire', 'Safira Profunda'],
  'Índigo Profundo': ['Deep Indigo', 'Índigo Profundo'],
  'Folio Marino': ['Marine Folio', 'Fólio Marinho'],
  'Nieve Zafiro': ['Sapphire Snow', 'Neve Safira'],
  'Papel en Color': ['Color Paper', 'Papel Colorido'],
  'Bruma Clara': ['Light Mist', 'Bruma Clara'],
  'Tinta Fría': ['Cool Ink', 'Tinta Fria'],
  'Cuarto Oscuro': ['Darkroom', 'Câmara Escura'],
  'Vampiro Royal': ['Royal Vampire', 'Vampiro Real'],
  'Sakura Nocturno': ['Night Sakura', 'Sakura Noturna'],
  'Latte Cósmico': ['Cosmic Latte', 'Latte Cósmico'],
  'Ámbar Cálido': ['Warm Amber', 'Âmbar Quente'],
  'Álbum Ciruela': ['Plum Album', 'Álbum Ameixa'],
  'Rosa Polvo': ['Dusty Rose', 'Rosa Antigo'],
  'Violeta Suave': ['Soft Violet', 'Violeta Suave'],
  'Crema Revelado': ['Developing Cream', 'Creme Revelação'],
  'Malva Clara': ['Light Mauve', 'Malva Clara'],
  'Negro Puro (OLED)': ['Pure Black (OLED)', 'Preto Puro (OLED)'],
  'Hielo OLED': ['OLED Ice', 'Gelo OLED'],
  'Esmeralda OLED': ['OLED Emerald', 'Esmeralda OLED'],
  'Amatista OLED': ['OLED Amethyst', 'Ametista OLED'],
  'Voltaje Azul': ['Blue Voltage', 'Voltagem Azul'],
  'Lima Láser': ['Laser Lime', 'Lima Laser'],
  'Selva Neón': ['Neon Jungle', 'Selva Neon'],
  'Cyberpunk Neón': ['Cyberpunk Neon', 'Cyberpunk Neon'],
  'Terminal Verde': ['Green Terminal', 'Terminal Verde'],
  'Plasma Morado': ['Purple Plasma', 'Plasma Roxo'],
  'Neón Cítrico': ['Citrus Neon', 'Neon Cítrico'],
  'Obsidiana Neón': ['Neon Obsidian', 'Obsidiana Neon'],
  'Sangre de Dragón': ['Dragon Blood', 'Sangue de Dragão'],
  'Lava Negra': ['Black Lava', 'Lava Negra'],
  'Fuego Solar': ['Solar Fire', 'Fogo Solar'],
  'Magma Violeta': ['Violet Magma', 'Magma Violeta'],
  'Grafito Radioactivo': ['Radioactive Graphite', 'Grafite Radioativo'],
  'Papel Oscuro': ['Dark Paper', 'Papel Escuro'],
  'Tinta Alto Contraste Claro': ['Light High Contrast Ink', 'Tinta Alto Contraste Claro'],
  'Tinta Alto Contraste Oscuro': ['Dark High Contrast Ink', 'Tinta Alto Contraste Escuro'],
  'Synthwave Atardecer': ['Synthwave Sunset', 'Pôr do Sol Synthwave'],
  'Rubí OLED': ['OLED Ruby', 'Rubi OLED'],
  'Abismo Turquesa': ['Turquoise Abyss', 'Abismo Turquesa'],
  'Fiordo Nórdico': ['Nordic Fjord', 'Fiorde Nórdico'],
  'Espresso Tostado': ['Roasted Espresso', 'Espresso Torrado'],
  'Matcha Suave': ['Soft Matcha', 'Matcha Suave'],
  'Amanecer Coral': ['Coral Dawn', 'Amanhecer Coral'],
  'Niebla Nórdica': ['Nordic Mist', 'Névoa Nórdica'],
  'Lavanda Editorial': ['Editorial Lavender', 'Lavanda Editorial'],
  'Papel Perla': ['Pearl Paper', 'Papel Pérola'],

  'Retirar custodia de la llave': ['Remove key custody', 'Remover custódia da chave'],
  'La copia del llavero y la llave de esta sesión se eliminarán. Para recuperar tus respaldos necesitarás la frase BIP-39.':
    [
      'The keychain copy and this session key will be removed. You will need the BIP-39 phrase to recover your backups.',
      'A cópia do chaveiro e a chave desta sessão serão removidas. Você precisará da frase BIP-39 para recuperar seus backups.'
    ],
  'El token se eliminará del llavero y de esta sesión. Necesitarás tu copia para volver a usarlo.':
    [
      'The token will be removed from the keychain and this session. You will need your copy to use it again.',
      'O token será removido do chaveiro e desta sessão. Você precisará da sua cópia para usá-lo novamente.'
    ],
  'Conservo mi frase BIP-39 fuera del equipo.': [
    'I keep my BIP-39 phrase outside this computer.',
    'Guardo minha frase BIP-39 fora deste computador.'
  ],
  'Conservo una copia del token anónimo.': [
    'I keep a copy of the anonymous token.',
    'Guardo uma cópia do token anônimo.'
  ],
  'Confirmar retirada': ['Confirm removal', 'Confirmar remoção'],

  'Desbloquear token': ['Unlock token', 'Desbloquear token'],
  'Token desbloqueado desde el llavero.': [
    'Token unlocked from keychain.',
    'Token desbloqueado pelo chaveiro.'
  ],
  'Token bajo custodia; pendiente de desbloquear.': [
    'Token in custody; waiting to unlock.',
    'Token sob custódia; aguardando desbloqueio.'
  ],
  'Procesando respaldo en este equipo…': [
    'Processing backup on this computer…',
    'Processando backup neste computador…'
  ],
  'Pendiente de verificar': ['Pending verification', 'Verificação pendente'],
  Verificando: ['Verifying', 'Verificando'],
  'Verificar modelo': ['Verify model', 'Verificar modelo'],
  'Exportación de archivo': ['File export', 'Exportação de arquivo'],

  Recursos: ['Resources', 'Recursos'],
  'Modelos, respaldos e infraestructura opcional.': [
    'Models, backups and optional infrastructure.',
    'Modelos, backups e infraestrutura opcional.'
  ],
  'Modelos IA': ['AI models', 'Modelos de IA'],
  Respaldos: ['Backups', 'Backups'],
  'Modelos IA compartidos': ['Shared AI models', 'Modelos de IA compartilhados'],
  'Una copia verificada por equipo, disponible para aplicaciones autorizadas.': [
    'One verified copy per computer, available to authorized apps.',
    'Uma cópia verificada por computador, disponível para aplicativos autorizados.'
  ],
  'Espacio compartido utilizado': ['Shared storage used', 'Espaço compartilhado utilizado'],
  'Espacio libre en el volumen': ['Free space on volume', 'Espaço livre no volume'],
  'Catálogo local': ['Local catalog', 'Catálogo local'],
  Revisión: ['Revision', 'Revisão'],
  'Sin catálogo firmado': ['No signed catalog', 'Sem catálogo assinado'],
  'Consultando el servicio…': ['Checking service…', 'Consultando o serviço…'],
  Verificado: ['Verified', 'Verificado'],
  'En pausa': ['Paused', 'Em pausa'],
  'Sin descargar': ['Not downloaded', 'Não baixado'],
  Descargando: ['Downloading', 'Baixando'],
  'Integridad no válida': ['Integrity check failed', 'Integridade inválida'],
  'Requerido por': ['Required by', 'Exigido por'],
  'Sin requisitos declarados': ['No declared requirements', 'Sem requisitos declarados'],
  Reanudar: ['Resume', 'Retomar'],
  Descargar: ['Download', 'Baixar'],
  Quitar: ['Remove', 'Remover'],
  'Todavía no hay modelos publicados en este catálogo.': [
    'No models have been published in this catalog yet.',
    'Ainda não há modelos publicados neste catálogo.'
  ],
  'No se ofrecen modelos ni runtimes sin metadatos firmados y licencia declarada.': [
    'Models and runtimes require signed metadata and a declared license.',
    'Modelos e runtimes exigem metadados assinados e licença declarada.'
  ],
  'Incorporar catálogo firmado': ['Import signed catalog', 'Importar catálogo assinado'],
  'Selecciona un catálogo local y comprueba su clave editorial antes de aceptarlo.': [
    'Select a local catalog and check its publisher key before accepting it.',
    'Selecione um catálogo local e confira sua chave editorial antes de aceitá-lo.'
  ],
  'Archivo del catálogo': ['Catalog file', 'Arquivo do catálogo'],
  'Elegir archivo': ['Choose file', 'Escolher arquivo'],
  'Revisar firma y editor': ['Review signature and publisher', 'Revisar assinatura e editor'],
  'Permitir HTTP de loopback para pruebas locales (solo desarrollo).': [
    'Allow loopback HTTP for local tests (development only).',
    'Permitir HTTP de loopback para testes locais (somente desenvolvimento).'
  ],
  'Llave Soberana y respaldos': ['Sovereign Key and backups', 'Chave Soberana e backups'],
  'Cifrado local autenticado. Tu llave permite verificar y recuperar sin conexión.': [
    'Authenticated local encryption. Your key allows offline verification and recovery.',
    'Criptografia local autenticada. Sua chave permite verificar e recuperar offline.'
  ],
  'Llave Soberana BIP-39': ['BIP-39 Sovereign Key', 'Chave Soberana BIP-39'],
  'Llave confirmada en esta sesión.': [
    'Key confirmed for this session.',
    'Chave confirmada nesta sessão.'
  ],
  'Sin llave desbloqueada.': ['No unlocked key.', 'Nenhuma chave desbloqueada.'],
  'Custodia en llavero nativo.': ['Stored in the native keychain.', 'Custódia no chaveiro nativo.'],
  'Configurar llave': ['Set up key', 'Configurar chave'],
  Desbloquear: ['Unlock', 'Desbloquear'],
  'Mostrar llave': ['Show key', 'Mostrar chave'],
  Bloquear: ['Lock', 'Bloquear'],
  'Retirar custodia': ['Remove keychain custody', 'Remover custódia'],
  'Crear respaldo local': ['Create local backup', 'Criar backup local'],
  'Elige una exportación de archivo. Los adaptadores automáticos de las apps se integrarán en los siguientes pasos.':
    [
      'Choose an exported file. Automatic app adapters will be integrated in later steps.',
      'Escolha um arquivo exportado. Os adaptadores automáticos serão integrados nos próximos passos.'
    ],
  'Archivo exportado': ['Exported file', 'Arquivo exportado'],
  'Destino .nbbackup': ['.nbbackup destination', 'Destino .nbbackup'],
  'Elegir destino': ['Choose destination', 'Escolher destino'],
  'Crear .nbbackup': ['Create .nbbackup', 'Criar .nbbackup'],
  'Verificar y restaurar': ['Verify and restore', 'Verificar e restaurar'],
  'La restauración produce una exportación verificada; cada app conserva la importación de sus datos.':
    [
      'Restore produces a verified export; each app remains responsible for importing its data.',
      'A restauração produz uma exportação verificada; cada aplicativo mantém a importação dos seus dados.'
    ],
  'Archivo .nbbackup': ['.nbbackup file', 'Arquivo .nbbackup'],
  'Verificar integridad': ['Verify integrity', 'Verificar integridade'],
  'Destino de la exportación restaurada': [
    'Restored export destination',
    'Destino da exportação restaurada'
  ],
  'Restaurar exportación': ['Restore export', 'Restaurar exportação'],
  'Contenido autenticado': ['Authenticated content', 'Conteúdo autenticado'],
  'Infraestructura opcional. El uso local sigue siendo gratuito y no necesita token.': [
    'Optional infrastructure. Local use remains free and requires no token.',
    'Infraestrutura opcional. O uso local continua gratuito e não exige token.'
  ],
  'Remotos desconectados': ['Remote services disconnected', 'Serviços remotos desconectados'],
  'Los servicios remotos aún no están conectados.': [
    'Remote services are not connected yet.',
    'Os serviços remotos ainda não estão conectados.'
  ],
  'Token anónimo': ['Anonymous token', 'Token anônimo'],
  'Sin cuenta, correo ni telemetría. Solo se comprueba el formato local, no saldo ni autenticación remota.':
    [
      'No account, email or telemetry. Only local syntax is checked; remote balance and authentication are unavailable.',
      'Sem conta, e-mail ou telemetria. Verifica-se apenas o formato local; saldo e autenticação remotos estão indisponíveis.'
    ],
  'Token de 16 dígitos': ['16-digit token', 'Token de 16 dígitos'],
  'Guardar en el llavero nativo': ['Save in native keychain', 'Salvar no chaveiro nativo'],
  'Guardar token': ['Save token', 'Salvar token'],
  'Retirar token': ['Remove token', 'Remover token'],
  'Token disponible localmente.': ['Token available locally.', 'Token disponível localmente.'],
  'Sin token local.': ['No local token.', 'Sem token local.'],
  'Estimación previa': ['Prior estimate', 'Estimativa prévia'],
  Servicio: ['Service', 'Serviço'],
  Aplicación: ['Application', 'Aplicativo'],
  'Bytes previstos': ['Expected bytes', 'Bytes previstos'],
  'Calcular estimación': ['Calculate estimate', 'Calcular estimativa'],
  'Estimación local, sin precio ni saldo remoto': [
    'Local estimate, without remote pricing or balance',
    'Estimativa local, sem preço ou saldo remoto'
  ],
  'Tramo fijo': ['Fixed tier', 'Faixa fixa'],
  'Cola efímera: sin retención remota en el contrato.': [
    'Ephemeral queue: no remote retention under the contract.',
    'Fila efêmera: sem retenção remota no contrato.'
  ],
  'Se recomienda liberar espacio; no se elimina ni sube ningún archivo automáticamente.': [
    'Freeing space is recommended; no file is automatically deleted or uploaded.',
    'Recomenda-se liberar espaço; nenhum arquivo é excluído ou enviado automaticamente.'
  ],
  'He revisado la estimación. Guardar solo como pendiente local.': [
    'I reviewed the estimate. Save only as locally pending.',
    'Revisei a estimativa. Salvar apenas como pendente local.'
  ],
  'Añadir a cola local': ['Add to local queue', 'Adicionar à fila local'],
  'Pendientes por aplicación': ['Pending requests by app', 'Pendências por aplicativo'],
  'Sin solicitudes pendientes.': ['No pending requests.', 'Sem solicitações pendentes.'],
  'Pendiente local': ['Locally pending', 'Pendente local'],
  'Revisar editor del catálogo': ['Review catalog publisher', 'Revisar editor do catálogo'],
  Cerrar: ['Close', 'Fechar'],
  'La firma se comprobará antes de incorporar el catálogo. Compara esta clave completa con una fuente de confianza.':
    [
      'The signature is checked before importing the catalog. Compare this complete key with a trusted source.',
      'A assinatura será verificada antes da importação. Compare esta chave completa com uma fonte confiável.'
    ],
  'Confío en esta clave editorial para el catálogo de modelos.': [
    'I trust this publisher key for the model catalog.',
    'Confio nesta chave editorial para o catálogo de modelos.'
  ],
  'Verificar e incorporar': ['Verify and import', 'Verificar e importar'],
  'Llave Soberana': ['Sovereign Key', 'Chave Soberana'],
  'Guarda tu frase fuera del equipo. Sin ella, no podrás recuperar un respaldo si pierdes la custodia local.':
    [
      'Keep your phrase outside this computer. Without it, you cannot recover a backup if local custody is lost.',
      'Guarde sua frase fora do computador. Sem ela, não poderá recuperar um backup se perder a custódia local.'
    ],
  palabras: ['words', 'palavras'],
  'Generar frase': ['Generate phrase', 'Gerar frase'],
  'Ya tengo una llave': ['I already have a key', 'Já tenho uma chave'],
  'Frase BIP-39': ['BIP-39 phrase', 'Frase BIP-39'],
  'Validar frase existente': ['Validate existing phrase', 'Validar frase existente'],
  'Anota la frase en orden y vuelve a escribirla para confirmar. No se registra ni se guarda en archivos planos.':
    [
      'Write the phrase down in order, then enter it again to confirm. It is not logged or saved in plain files.',
      'Anote a frase em ordem e digite-a novamente para confirmar. Ela não é registrada nem salva em arquivos simples.'
    ],
  'Confirmar frase completa': ['Confirm full phrase', 'Confirmar frase completa'],
  'Guardar opcionalmente en el llavero nativo': [
    'Optionally save in native keychain',
    'Salvar opcionalmente no chaveiro nativo'
  ],
  'Confirmar y ocultar llave': ['Confirm and hide key', 'Confirmar e ocultar chave'],
  'Mantén esta frase en privado. Ciérrala al terminar.': [
    'Keep this phrase private. Close it when finished.',
    'Mantenha esta frase em segredo. Feche-a ao terminar.'
  ],
  'Ocultar llave': ['Hide key', 'Ocultar chave'],
  'Quitar modelo compartido': ['Remove shared model', 'Remover modelo compartilhado'],
  'Las aplicaciones que lo necesiten deberán descargarlo otra vez. No se eliminan sus datos.': [
    'Apps that need it will have to download it again. Their data is preserved.',
    'Os aplicativos que precisarem dele terão de baixá-lo novamente. Seus dados são preservados.'
  ],
  'Recursos compartidos': ['Shared resources', 'Recursos compartilhados'],
  'Catálogo firmado incorporado.': ['Signed catalog imported.', 'Catálogo assinado importado.'],
  'Llave Soberana confirmada.': ['Sovereign Key confirmed.', 'Chave Soberana confirmada.'],
  'Llave desbloqueada desde el llavero.': [
    'Key unlocked from keychain.',
    'Chave desbloqueada pelo chaveiro.'
  ],
  'Custodia retirada del llavero.': ['Keychain custody removed.', 'Custódia removida do chaveiro.'],
  'Respaldo cifrado y autenticado creado.': [
    'Encrypted and authenticated backup created.',
    'Backup criptografado e autenticado criado.'
  ],
  'Integridad completa verificada sin conexión.': [
    'Full integrity verified offline.',
    'Integridade completa verificada offline.'
  ],
  'Exportación restaurada y verificada.': [
    'Export restored and verified.',
    'Exportação restaurada e verificada.'
  ],
  'Token guardado localmente; servicios remotos desconectados.': [
    'Token saved locally; remote services disconnected.',
    'Token salvo localmente; serviços remotos desconectados.'
  ],
  'Token retirado.': ['Token removed.', 'Token removido.'],
  'Solicitud añadida a la cola local.': [
    'Request added to local queue.',
    'Solicitação adicionada à fila local.'
  ],
  'Modelo retirado del almacén compartido.': [
    'Model removed from shared storage.',
    'Modelo removido do armazenamento compartilhado.'
  ],
  'Vincula dispositivos en tu red local.': [
    'Link devices on your local network.',
    'Vincule dispositivos na sua rede local.'
  ],
  Activo: ['Active', 'Ativo'],
  Desactivado: ['Off', 'Desativado'],
  'No se pudo consultar el estado de Mesh.': [
    'Could not check Mesh status.',
    'Não foi possível consultar o estado do Mesh.'
  ],
  'Volver a comprobar': ['Check again', 'Verificar novamente'],
  'Activa Mesh para vincular dispositivos. Las aplicaciones mantienen su funcionamiento offline.': [
    'Enable Mesh to link devices. Your apps keep working offline.',
    'Ative o Mesh para vincular dispositivos. Os aplicativos continuam funcionando offline.'
  ],
  'Nombre de este equipo': ['This computer’s name', 'Nome deste computador'],
  'Conectar desde': ['Connect from', 'Conectar a partir de'],
  'Solo este equipo': ['This computer only', 'Somente este computador'],
  'Red local': ['Local network', 'Rede local'],
  'Descubrir dispositivos en la red local': [
    'Discover devices on the local network',
    'Descobrir dispositivos na rede local'
  ],
  'Activar NB Mesh': ['Enable NB Mesh', 'Ativar NB Mesh'],
  'NB Mesh activado.': ['NB Mesh enabled.', 'NB Mesh ativado.'],
  'NB Mesh desactivado.': ['NB Mesh disabled.', 'NB Mesh desativado.'],
  'Descubrimiento activo': ['Discovery active', 'Descoberta ativa'],
  'Sin descubrimiento. Puedes usar la invitación manual.': [
    'Discovery unavailable. You can use a manual invitation.',
    'Descoberta indisponível. Você pode usar o convite manual.'
  ],
  Desactivar: ['Disable', 'Desativar'],
  'Dirección de este equipo': ['This computer’s address', 'Endereço deste computador'],
  'Identidad temporal de esta sesión': [
    'Temporary identity for this session',
    'Identidade temporária desta sessão'
  ],
  'Vincular dispositivo': ['Link device', 'Vincular dispositivo'],
  'Hay una invitación activa. Puedes cancelarla o crear otra.': [
    'An invitation is active. You can cancel it or create another.',
    'Há um convite ativo. Você pode cancelá-lo ou criar outro.'
  ],
  'Cancelar invitación': ['Cancel invitation', 'Cancelar convite'],
  'Tengo una invitación': ['I have an invitation', 'Tenho um convite'],
  'Invitación manual': ['Manual invitation', 'Convite manual'],
  'Incluye dirección, huella y código. Funciona sin descubrimiento local.': [
    'Includes address, fingerprint and code. Works without local discovery.',
    'Inclui endereço, impressão digital e código. Funciona sem descoberta local.'
  ],
  'Revisar invitación': ['Review invitation', 'Revisar convite'],
  'Dispositivos vinculados': ['Linked devices', 'Dispositivos vinculados'],
  'Sin dispositivos vinculados.': ['No linked devices.', 'Nenhum dispositivo vinculado.'],
  'Esperando confirmación': ['Waiting for confirmation', 'Aguardando confirmação'],
  'Compara este código en ambos dispositivos.': [
    'Compare this code on both devices.',
    'Compare este código nos dois dispositivos.'
  ],
  'El código coincide en ambos dispositivos.': [
    'The code matches on both devices.',
    'O código é igual nos dois dispositivos.'
  ],
  'Autorizar el estado de conexión en NB Hub': [
    'Allow connection status in NB Hub',
    'Autorizar o estado da conexão no NB Hub'
  ],
  'Esperando la confirmación del otro dispositivo.': [
    'Waiting for confirmation on the other device.',
    'Aguardando confirmação no outro dispositivo.'
  ],
  'Cancelar vínculo': ['Cancel link', 'Cancelar vínculo'],
  Rechazar: ['Reject', 'Rejeitar'],
  'Confirmar vínculo': ['Confirm link', 'Confirmar vínculo'],
  'Confirmación enviada.': ['Confirmation sent.', 'Confirmação enviada.'],
  'Vinculación rechazada.': ['Link rejected.', 'Vínculo rejeitado.'],
  'Dispositivo conectado y verificado.': [
    'Device connected and verified.',
    'Dispositivo conectado e verificado.'
  ],
  Reconectar: ['Reconnect', 'Reconectar'],
  'Reconexión solicitada.': ['Reconnection requested.', 'Reconexão solicitada.'],
  Revocar: ['Revoke', 'Revogar'],
  Revocado: ['Revoked', 'Revogado'],
  'En línea': ['Online', 'Online'],
  Desconectado: ['Disconnected', 'Desconectado'],
  'Última actividad': ['Last activity', 'Última atividade'],
  'Sin actividad confirmada': ['No confirmed activity', 'Sem atividade confirmada'],
  'NB Hub · Estado de conexión': ['NB Hub · Connection status', 'NB Hub · Estado da conexão'],
  'Sin funciones autorizadas': ['No functions authorized', 'Nenhuma função autorizada'],
  'Identidad del dispositivo': ['Device identity', 'Identidade do dispositivo'],
  'Dirección actual (opcional)': ['Current address (optional)', 'Endereço atual (opcional)'],
  'Detectados en la red': ['Discovered on the network', 'Detectados na rede'],
  'El descubrimiento no verifica la identidad ni concede permisos.': [
    'Discovery does not verify identity or grant permissions.',
    'A descoberta não verifica a identidade nem concede permissões.'
  ],
  'Sin verificar': ['Unverified', 'Não verificado'],
  'Confirmar dispositivo': ['Confirm device', 'Confirmar dispositivo'],
  'Código QR de emparejamiento': ['Pairing QR code', 'Código QR de pareamento'],
  'Caduca en': ['Expires in', 'Expira em'],
  'Un solo uso': ['Single use', 'Uso único'],
  'Escanea el QR desde el otro dispositivo o introduce la invitación manual.': [
    'Scan the QR on the other device or enter the manual invitation.',
    'Leia o QR no outro dispositivo ou insira o convite manual.'
  ],
  'Dirección y puerto': ['Address and port', 'Endereço e porta'],
  'Huella de este equipo': ['This computer’s fingerprint', 'Impressão digital deste computador'],
  'La invitación ha caducado.': ['The invitation expired.', 'O convite expirou.'],
  'Crear otra invitación': ['Create another invitation', 'Criar outro convite'],
  'Revocar dispositivo': ['Revoke device', 'Revogar dispositivo'],
  'Se cerrarán sus conexiones y no podrá reconectarse con esta identidad. Los datos de tus aplicaciones se conservan.':
    [
      'Its connections will close and it will not be able to reconnect with this identity. Your app data is preserved.',
      'As conexões serão encerradas e o dispositivo não poderá reconectar com esta identidade. Os dados dos seus aplicativos serão preservados.'
    ],
  'Dispositivo detectado': ['Detected device', 'Dispositivo detectado'],
  'Dispositivo revocado. Sus conexiones se cerraron.': [
    'Device revoked. Its connections were closed.',
    'Dispositivo revogado. Suas conexões foram encerradas.'
  ],
  'Esperando al otro dispositivo.': [
    'Waiting for the other device.',
    'Aguardando o outro dispositivo.'
  ],
  'No se pudo abrir el llavero del sistema. Mesh sigue desactivado.': [
    'Could not open the system key store. Mesh remains off.',
    'Não foi possível abrir o cofre de chaves do sistema. O Mesh continua desativado.'
  ],
  'La identidad del dispositivo cambió. No se conectó.': [
    'The device identity changed. No connection was made.',
    'A identidade do dispositivo mudou. A conexão não foi estabelecida.'
  ],
  'La invitación ha caducado. Crea una nueva.': [
    'The invitation expired. Create a new one.',
    'O convite expirou. Crie um novo.'
  ],
  'La invitación ya se usó o no es válida.': [
    'The invitation has been used or is invalid.',
    'O convite já foi usado ou é inválido.'
  ],
  'El vínculo fue revocado. No se restableció la conexión.': [
    'The link was revoked. The connection was not restored.',
    'O vínculo foi revogado. A conexão não foi restabelecida.'
  ],
  'El dispositivo no está autorizado.': [
    'The device is not authorized.',
    'O dispositivo não está autorizado.'
  ],
  'Esa función todavía no está disponible en Mesh.': [
    'That function is not yet available in Mesh.',
    'Essa função ainda não está disponível no Mesh.'
  ],
  'Mesh está ocupado. Espera e inténtalo de nuevo.': [
    'Mesh is busy. Wait and try again.',
    'O Mesh está ocupado. Aguarde e tente novamente.'
  ],
  'El dispositivo ya está conectado.': [
    'The device is already connected.',
    'O dispositivo já está conectado.'
  ],
  'No se pudo abrir de forma segura el almacén de Mesh.': [
    'Could not safely open Mesh storage.',
    'Não foi possível abrir o armazenamento do Mesh com segurança.'
  ],
  'No se pudo leer la identidad o confianza guardada de Mesh.': [
    'Could not read the saved Mesh identity or trust.',
    'Não foi possível ler a identidade ou confiança salva do Mesh.'
  ],
  'No se pudo conservar el cambio. Comprueba el almacenamiento.': [
    'Could not save the change. Check storage.',
    'Não foi possível salvar a alteração. Verifique o armazenamento.'
  ],
  'Activa Mesh antes de vincular un dispositivo.': [
    'Enable Mesh before linking a device.',
    'Ative o Mesh antes de vincular um dispositivo.'
  ],
  'Revisa la dirección y la invitación del dispositivo.': [
    'Check the device address and invitation.',
    'Verifique o endereço e o convite do dispositivo.'
  ],
  'No se pudo mantener la conexión. Revisa la red y vuelve a intentarlo.': [
    'The connection was lost. Check the network and try again.',
    'A conexão foi perdida. Verifique a rede e tente novamente.'
  ],
  'Se alcanzó el límite de conexiones o dispositivos de Mesh.': [
    'The Mesh connection or device limit was reached.',
    'O limite de conexões ou dispositivos Mesh foi atingido.'
  ],
  'No se pudo completar la operación de Mesh. Vuelve a intentarlo.': [
    'Could not complete the Mesh operation. Try again.',
    'Não foi possível concluir a operação do Mesh. Tente novamente.'
  ],
  'Buscando actualizaciones…': ['Checking for updates…', 'Buscando atualizações…'],
  'Verificando la descarga…': ['Verifying download…', 'Verificando o download…'],
  'Descargando…': ['Downloading…', 'Baixando…'],
  'Instalando y verificando…': ['Installing and verifying…', 'Instalando e verificando…'],
  'Quitando la copia administrada…': ['Removing managed copy…', 'Removendo a cópia gerenciada…'],
  'Retirando la descarga…': ['Removing download…', 'Removendo o download…'],
  'Progreso de descarga': ['Download progress', 'Progresso do download'],
  'Operación en curso': ['Operation in progress', 'Operação em andamento'],
  'No se pudo completar la operación.': [
    'The operation could not be completed.',
    'Não foi possível concluir a operação.'
  ],
  'Descarga dañada': ['Corrupted download', 'Download corrompido'],
  'Instalación pendiente': ['Installation pending', 'Instalação pendente'],
  'Descarga verificada. Puedes continuar con la instalación.': [
    'Download verified. You can continue with installation.',
    'Download verificado. Você pode continuar a instalação.'
  ],
  'Puedes continuar desde donde quedó la descarga.': [
    'You can resume the download.',
    'Você pode retomar o download.'
  ],
  'Actualización disponible': ['Update available', 'Atualização disponível'],
  'Conectando con NB Sound': ['Connecting to NB Sound', 'Conectando ao NB Sound'],
  'Conectando con NB Books': ['Connecting to NB Books', 'Conectando ao NB Books'],
  'Si solicita permiso, confírmalo en su ventana.': [
    'If permission is requested, confirm it in its window.',
    'Se uma permissão for solicitada, confirme na janela do aplicativo.'
  ],
  'Cancelar conexión': ['Cancel connection', 'Cancelar conexão'],
  'Cancelando…': ['Cancelling…', 'Cancelando…'],
  'Cerrar aviso': ['Dismiss notice', 'Fechar aviso'],
  'Seleccionar ejecutable': ['Select executable', 'Selecionar executável'],
  'Descargar e instalar': ['Download and install', 'Baixar e instalar'],
  Actualizar: ['Update', 'Atualizar'],
  'Buscar actualizaciones': ['Check for updates', 'Buscar atualizações'],
  'Quitar copia administrada': ['Remove managed copy', 'Remover cópia gerenciada'],
  'Copia administrada ·': ['Managed copy ·', 'Cópia gerenciada ·'],
  'No se pudo verificar la copia administrada. Quítala y vuelve a instalarla; tus datos se conservan.':
    [
      'The managed copy could not be verified. Remove it and reinstall; your data is preserved.',
      'Não foi possível verificar a cópia gerenciada. Remova e reinstale; seus dados serão preservados.'
    ],
  'Comprobando…': ['Checking…', 'Verificando…'],
  'Gestionar conexión': ['Manage connection', 'Gerenciar conexão'],
  Conectar: ['Connect', 'Conectar'],
  Desconectar: ['Disconnect', 'Desconectar'],
  'Desconectando…': ['Disconnecting…', 'Desconectando…'],
  'Abriendo…': ['Opening…', 'Abrindo…'],
  Instalar: ['Install', 'Instalar'],
  Vincular: ['Link application', 'Vincular aplicativo'],
  'Comprueba las actualizaciones para instalar una versión disponible.': [
    'Check for updates to install an available version.',
    'Busque atualizações para instalar uma versão disponível.'
  ],
  Comprobar: ['Check', 'Verificar'],
  Pausar: ['Pause', 'Pausar'],
  'La instalación de': ['The installation of', 'A instalação de'],
  'está pendiente. Puedes continuar desde donde quedó.': [
    'is pending. You can resume where it stopped.',
    'está pendente. Você pode continuar de onde parou.'
  ],
  Continuar: ['Resume', 'Continuar'],
  'La descarga no supera la verificación. Descártala para volver a descargarla.': [
    'The download failed verification. Discard it to download again.',
    'O download não passou na verificação. Descarte para baixar novamente.'
  ],
  'Descartar descarga': ['Discard download', 'Descartar download'],
  'Descartar preparación': ['Discard preparation', 'Descartar preparação'],
  'Vincula una aplicación desde la vista Todas.': [
    'Link an application from the All view.',
    'Vincule um aplicativo na visualização Todos.'
  ],
  'Ver todas': ['View all', 'Ver todos'],
  'Este equipo': ['This computer', 'Este computador'],
  'Copias automáticas': ['Automatic backups', 'Backups automáticos'],
  'No se pudo confirmar la frecuencia en NB Sound.': [
    'The frequency could not be confirmed in NB Sound.',
    'Não foi possível confirmar a frequência no NB Sound.'
  ],
  'No se pudo confirmar la frecuencia en NB Books.': [
    'The frequency could not be confirmed in NB Books.',
    'Não foi possível confirmar a frequência no NB Books.'
  ],
  Conectado: ['Connected', 'Conectado'],
  'Sin autorización activa': ['No active authorization', 'Sem autorização ativa'],
  'Sin funciones compartidas': ['No shared features', 'Sem funções compartilhadas'],
  'Cargando…': ['Loading…', 'Carregando…'],
  'Cargando ajustes…': ['Loading settings…', 'Carregando configurações…'],
  'No se pudieron cargar los ajustes. Vuelve a intentarlo.': [
    'Settings could not be loaded. Try again.',
    'Não foi possível carregar as configurações. Tente novamente.'
  ],
  'Conectar NB Sound': ['Connect NB Sound', 'Conectar NB Sound'],
  'Conectar NB Books': ['Connect NB Books', 'Conectar NB Books'],
  'NB Sound compartirá la frecuencia de sus copias de seguridad. Si está cerrado, se abrirá.': [
    'NB Sound will share its backup frequency. If it is closed, it will open.',
    'O NB Sound compartilhará a frequência dos backups. Se estiver fechado, será aberto.'
  ],
  'NB Books compartirá la frecuencia de sus copias de seguridad. Si está cerrado, se abrirá.': [
    'NB Books will share its backup frequency. If it is closed, it will open.',
    'O NB Books compartilhará a frequência dos backups. Se estiver fechado, será aberto.'
  ],
  'Consultar la frecuencia': ['Read the frequency', 'Consultar a frequência'],
  'Cambiar entre nunca, diario, semanal y mensual': [
    'Choose never, daily, weekly or monthly',
    'Escolher nunca, diário, semanal ou mensal'
  ],
  'Recibir los cambios realizados desde NB Sound': [
    'Receive changes made in NB Sound',
    'Receber alterações feitas no NB Sound'
  ],
  'Recibir los cambios realizados desde NB Books': [
    'Receive changes made in NB Books',
    'Receber alterações feitas no NB Books'
  ],
  'Requiere una versión compatible de NB Sound. Si NB Sound pide confirmación en su ventana, podrá recordar tu autorización. Puedes revocarla allí, en Ajustes → NB Hub. Desconectar mantiene NB Sound abierto y conserva los permisos recordados.':
    [
      'Requires a compatible NB Sound version. NB Sound may ask for confirmation and remember your authorization. You can revoke it in NB Sound Settings → NB Hub. Disconnecting keeps NB Sound open and preserves remembered permissions.',
      'Requer uma versão compatível do NB Sound. O NB Sound pode pedir confirmação e lembrar sua autorização. Você pode revogá-la em Configurações → NB Hub do NB Sound. Desconectar mantém o NB Sound aberto e preserva as permissões lembradas.'
    ],
  'Requiere una versión compatible de NB Books. Si NB Books pide confirmación en su ventana, podrá recordar tu autorización. Puedes revocarla allí, en Ajustes → NB Hub. Desconectar mantiene NB Books abierto y conserva los permisos recordados.':
    [
      'Requires a compatible NB Books version. NB Books may ask for confirmation and remember your authorization. You can revoke it in NB Books Settings → NB Hub. Disconnecting keeps NB Books open and preserves remembered permissions.',
      'Requer uma versão compatível do NB Books. O NB Books pode pedir confirmação e lembrar sua autorização. Você pode revogá-la em Configurações → NB Hub do NB Books. Desconectar mantém o NB Books aberto e preserva as permissões lembradas.'
    ],
  Cancelar: ['Cancel', 'Cancelar'],
  'Tamaño de descarga:': ['Download size:', 'Tamanho do download:'],
  Cierra: ['Close', 'Feche'],
  'antes de continuar. Tus datos permanecen bajo el control de': [
    'before continuing. Your data remains under the control of',
    'antes de continuar. Seus dados permanecem sob o controle de'
  ],
  Nunca: ['Never', 'Nunca'],
  'Cada día': ['Every day', 'Todos os dias'],
  'Cada semana': ['Every week', 'Toda semana'],
  'Cada mes': ['Every month', 'Todo mês'],
  Actualizaciones: ['Updates', 'Atualizações'],
  'NB Hub administra sus propias actualizaciones, además de las aplicaciones compatibles.': [
    'NB Hub manages its own updates as well as compatible applications.',
    'O NB Hub gerencia suas próprias atualizações e as dos aplicativos compatíveis.'
  ],
  'Estás usando una compilación local. La instalación automática se habilita al ejecutar un paquete compatible de NB Hub.':
    [
      'You are using a local build. Automatic installation is available when running a compatible NB Hub package.',
      'Você está usando uma compilação local. A instalação automática fica disponível com um pacote compatível do NB Hub.'
    ],
  'La búsqueda es manual. Los paquetes se verifican con la firma de NB Hub antes de instalarlos.': [
    'Checks are manual. Packages are verified with the NB Hub signature before installation.',
    'A busca é manual. Os pacotes são verificados com a assinatura do NB Hub antes da instalação.'
  ],
  'El canal consultado no ofrece una versión más reciente.': [
    'The selected channel has no newer version.',
    'O canal consultado não oferece uma versão mais recente.'
  ],
  'Descargando y verificando el paquete…': [
    'Downloading and verifying the package…',
    'Baixando e verificando o pacote…'
  ],
  'Instalar y reiniciar': ['Install and restart', 'Instalar e reiniciar'],
  'Descargar y verificar': ['Download and verify', 'Baixar e verificar'],
  'Elegir paquete firmado': ['Choose signed package', 'Escolher pacote assinado'],
  'Actualizar NB Hub': ['Update NB Hub', 'Atualizar NB Hub'],
  'Se instalará la versión {version} y NB Hub se reiniciará. Sus conexiones locales se interrumpirán durante el cambio. Las otras aplicaciones conservan sus datos y siguen funcionando.':
    [
      'Version {version} will be installed and NB Hub will restart. Its local connections will be interrupted during the change. Other applications keep their data and continue working.',
      'A versão {version} será instalada e o NB Hub será reiniciado. Suas conexões locais serão interrompidas durante a alteração. Os outros aplicativos preservam seus dados e continuam funcionando.'
    ],
  'El sistema puede solicitar permisos para reemplazar los archivos del programa.': [
    'The system may request permission to replace program files.',
    'O sistema pode solicitar permissão para substituir os arquivos do programa.'
  ],
  'Consultando versión…': ['Checking version…', 'Consultando versão…'],
  'Paquete verificado': ['Verified package', 'Pacote verificado'],
  Instalando: ['Installing', 'Instalando'],
  'Versión disponible': ['Version available', 'Versão disponível'],
  'Comprobar actualizaciones': ['Check for updates', 'Buscar atualizações'],
  'Cuadrícula pequeña': ['Small grid', 'Grade pequena'],
  'Cuadrícula mediana': ['Medium grid', 'Grade média'],
  'Cuadrícula grande': ['Large grid', 'Grade grande'],
  Lista: ['List', 'Lista'],
  'Tu centro de aplicaciones': ['Your application hub', 'Seu centro de aplicativos'],
  'Finanzas personales': ['Personal finance', 'Finanças pessoais'],
  Documentos: ['Documents', 'Documentos'],
  Recuerdos: ['Memories', 'Memórias'],
  'Instalada por NB Hub': ['Installed by NB Hub', 'Instalado pelo NB Hub'],
  'Vinculada a NB Hub': ['Linked to NB Hub', 'Vinculado ao NB Hub'],
  'Detectada sin vincular': ['Detected, not linked', 'Detectado, não vinculado'],
  'La copia elegida no está disponible': [
    'The selected copy is unavailable',
    'A cópia escolhida está indisponível'
  ],
  'Disponible para instalar': ['Available to install', 'Disponível para instalar'],
  'Sin instalación compatible': ['No compatible installation', 'Sem instalação compatível'],
  Próximamente: ['Coming soon', 'Em breve'],
  'Requiere reparación': ['Repair required', 'Requer reparo'],
  'Ver detalles': ['View details', 'Ver detalhes'],
  'Usar instalación detectada': ['Use detected installation', 'Usar instalação detectada'],
  'Usar instalación': ['Use installation', 'Usar instalação'],
  'Buscar disponibilidad': ['Check availability', 'Verificar disponibilidade'],
  'Resumen de aplicaciones': ['Application overview', 'Resumo dos aplicativos'],
  'TU SUITE, EN ESTE EQUIPO': ['YOUR SUITE ON THIS COMPUTER', 'SUA SUÍTE NESTE COMPUTADOR'],
  'aplicaciones encontradas': ['applications found', 'aplicativos encontrados'],
  'De las 6 aplicaciones de la suite.': [
    'Of the 6 suite applications.',
    'Dos 6 aplicativos da suíte.'
  ],
  'sin vincular': ['not linked', 'não vinculados'],
  administradas: ['managed', 'gerenciados'],
  instalables: ['available to install', 'disponíveis para instalar'],
  'Ver en este equipo': ['View on this computer', 'Ver neste computador'],
  'Ver detectadas': ['View detected apps', 'Ver detectados'],
  'SERVICIO LOCAL': ['LOCAL SERVICE', 'SERVIÇO LOCAL'],
  'NB Sound comparte funciones autorizadas.': [
    'NB Sound shares authorized features.',
    'O NB Sound compartilha funções autorizadas.'
  ],
  'NB Books comparte funciones autorizadas.': [
    'NB Books shares authorized features.',
    'O NB Books compartilha funções autorizadas.'
  ],
  'NB Sound y NB Books comparten funciones autorizadas.': [
    'NB Sound and NB Books share authorized features.',
    'O NB Sound e o NB Books compartilham funções autorizadas.'
  ],
  'Las aplicaciones mantienen sus datos y permisos propios.': [
    'Applications keep their own data and permissions.',
    'Os aplicativos mantêm seus próprios dados e permissões.'
  ],
  'Buscando aplicaciones…': ['Finding applications…', 'Buscando aplicativos…'],
  'Detección activa': ['Discovery active', 'Detecção ativa'],
  'Comprobación periódica': ['Periodic checks', 'Verificação periódica'],
  'Algunas ubicaciones no se pudieron revisar por completo.': [
    'Some locations could not be fully checked.',
    'Alguns locais não puderam ser verificados por completo.'
  ],
  'Ver conexiones': ['View connections', 'Ver conexões'],
  Todas: ['All', 'Todos'],
  'En este equipo': ['On this computer', 'Neste computador'],
  Detectadas: ['Detected', 'Detectados'],
  Instalables: ['Available to install', 'Disponíveis para instalar'],
  Próximas: ['Coming soon', 'Em breve'],
  Versión: ['Version', 'Versão'],
  'Sin versión de escritorio distribuible.': [
    'No distributable desktop version.',
    'Sem versão de desktop distribuível.'
  ],
  'Elige otra copia para volver a usarla.': [
    'Choose another copy to use it again.',
    'Escolha outra cópia para voltar a usar.'
  ],
  'copias detectadas. La selección manual permite elegir otra.': [
    'copies found. You can select another manually.',
    'cópias encontradas. A seleção manual permite escolher outra.'
  ],
  'No hay aplicaciones con estos filtros.': [
    'No applications match these filters.',
    'Nenhum aplicativo corresponde a estes filtros.'
  ],
  'Sin versión de escritorio distribuible. No se ofrecen descargas ni funciones anticipadas.': [
    'No distributable desktop version. Downloads and unreleased features are not offered.',
    'Sem versão de desktop distribuível. Não são oferecidos downloads nem funções antecipadas.'
  ],
  'Copias detectadas': ['Detected copies', 'Cópias detectadas'],
  'Usar una instalación no autoriza el acceso a sus datos. Cada aplicación solicita sus permisos por separado.':
    [
      'Using an installation does not grant access to its data. Each application requests its permissions separately.',
      'Usar uma instalação não autoriza o acesso aos seus dados. Cada aplicativo solicita suas permissões separadamente.'
    ],
  'Opciones de': ['Options for', 'Opções de'],
  'aplicación encontrada': ['application found', 'aplicativo encontrado'],
  administrada: ['managed', 'gerenciado'],
  instalable: ['available to install', 'disponível para instalar'],
  'Autorización recordada · Abre NB Sound para sincronizar': [
    'Authorization remembered · Open NB Sound to sync',
    'Autorização lembrada · Abra o NB Sound para sincronizar'
  ],
  'Autorización recordada · Abre NB Books para sincronizar': [
    'Authorization remembered · Open NB Books to sync',
    'Autorização lembrada · Abra o NB Books para sincronizar'
  ],
  'Autorización revocada en NB Sound': [
    'Authorization revoked in NB Sound',
    'Autorização revogada no NB Sound'
  ],
  'Autorización revocada en NB Books': [
    'Authorization revoked in NB Books',
    'Autorização revogada no NB Books'
  ],
  'Abrir NB Sound': ['Open NB Sound', 'Abrir o NB Sound'],
  'Abrir NB Books': ['Open NB Books', 'Abrir o NB Books'],
  'Restaurar nombre': ['Restore name', 'Restaurar nome'],
  'Nombre del equipo guardado.': ['Device name saved.', 'Nome do dispositivo salvo.'],
  'Nombre del equipo restaurado al del sistema.': [
    'Device name restored to system name.',
    'Nome do dispositivo restaurado para o do sistema.'
  ],
  'Introduce una invitación': ['Enter an invitation', 'Inserir um convite'],
  'Crear nueva': ['Create new', 'Criar nova'],
  'No se pudo actualizar el perfil.': [
    'Could not update profile.',
    'Não foi possível atualizar o perfil.'
  ],
  'No se pudo restaurar el nombre.': [
    'Could not restore the name.',
    'Não foi possível restaurar o nome.'
  ],
  'No se pudo cambiar la foto.': [
    'Could not change the picture.',
    'Não foi possível alterar a foto.'
  ]
};
/** Traduce mensajes operativos y conserva el texto español si falta una entrada. */
export function localize(locale: Locale, message: string): string {
  const pair = messages[message];
  return !pair || locale === 'es' ? message : pair[locale === 'en' ? 0 : 1];
}
