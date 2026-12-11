use std::borrow::Cow;
use steamworks::SteamAPIInitError;

use crate::cloud::CloudError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    English,
    PortugueseBrazil,
}

impl Locale {
    pub fn from_preference(value: Option<&str>) -> Self {
        match value {
            Some("pt-BR") => Self::PortugueseBrazil,
            _ => Self::default(),
        }
    }

    pub fn preference(self) -> &'static str {
        self.choose("en", "pt-BR")
    }

    pub fn choose<T>(self, english: T, portuguese: T) -> T {
        match self {
            Self::English => english,
            Self::PortugueseBrazil => portuguese,
        }
    }

    pub fn text(self, text: Text) -> &'static str {
        self.choose(text.0, text.1)
    }

    pub fn files(self, count: usize) -> String {
        let noun = if count == 1 {
            self.choose("file", "arquivo")
        } else {
            self.choose("files", "arquivos")
        };
        format!("{count} {noun}")
    }

    pub fn cloud_error(self, error: &CloudError) -> Cow<'static, str> {
        use CloudError as E;

        let localized = |english, portuguese| Cow::Borrowed(self.choose(english, portuguese));

        match error {
            E::Initialization { app_id, source } => {
                let summary = self.choose("Could not connect to App ID", "Falha ao conectar ao App ID");
                let reason = match source {
                    SteamAPIInitError::NoSteamClient(_) => self.choose("Open Steam and sign in.", "Abra a Steam e entre na sua conta."),
                    SteamAPIInitError::VersionMismatch(_) => self.choose("Update Steam and try again.", "Atualize a Steam e tente novamente."),
                    SteamAPIInitError::FailedGeneric(_) => self.choose("Check that Steam is open and the game is in your library.", "Confira se a Steam está aberta e se o jogo está na sua biblioteca."),
                };
                format!("{summary} {app_id}. {reason}").into()
            }
            E::WrongApp { requested, actual } => match self {
                Self::English => format!("Steam opened App ID {actual} instead of {requested}. Check the working folder for steam_appid.txt."),
                Self::PortugueseBrazil => format!("A Steam abriu o App ID {actual} em vez de {requested}. Verifique se há um steam_appid.txt na pasta de execução."),
            }.into(),
            E::MissingLicense(app_id) => match self {
                Self::English => format!("The signed-in account does not have a license for App ID {app_id}."),
                Self::PortugueseBrazil => format!("A conta ativa não tem licença para o App ID {app_id}."),
            }.into(),
            E::Save { path, source } => {
                let summary = self.choose("Could not save", "Não foi possível salvar");
                if let Some(code) = source.raw_os_error() {
                    let windows_error = self.choose("Windows error", "erro do Windows");
                    format!("{summary} {} ({windows_error} {code}).", path.display()).into()
                } else {
                    format!("{summary} {}.", path.display()).into()
                }
            }
            E::Offline => localized("Steam is offline. Check your connection and sign-in status.", "A Steam está offline. Confira sua conexão e se a conta está conectada."),
            E::StorageUnavailable => localized("Steam did not provide a storage interface for this game.", "A Steam não disponibilizou a interface de armazenamento do jogo."),
            E::ListingUnavailable => localized("Steam did not return the file list. Try refreshing.", "A Steam não retornou a lista de arquivos. Tente atualizar."),
            E::ListingChanged => localized("The list changed while it was being read. Select Refresh.", "A lista mudou durante a leitura. Clique em Atualizar."),
            E::InvalidRemoteName => localized("Steam returned a filename with invalid UTF-8.", "A Steam retornou um nome de arquivo inválido para UTF-8."),
            E::OutOfMemory => localized("There is not enough memory to download the file.", "Memória insuficiente para baixar o arquivo."),
            E::IncompleteRead => localized("Steam returned an incomplete file. Refresh the list and try again.", "A Steam retornou um arquivo incompleto. Atualize a lista e tente novamente."),
            E::CloudDisabled => self.text(text::CLOUD_DISABLED).into(),
            E::DeleteRejected => localized("Steam refused to delete the file.", "A Steam recusou a exclusão."),
            E::SessionChanged => localized("The Steam session changed or went offline. Connect again.", "A sessão da Steam mudou ou ficou offline. Conecte novamente."),
            E::InvalidName => localized("The filename is invalid.", "O nome do arquivo é inválido."),
            E::FileChanged => localized("The file changed or was removed. Refresh the list before trying again.", "O arquivo mudou ou foi removido. Atualize a lista antes de tentar novamente."),
            E::NotConnected => localized("Connect to an App ID first.", "Conecte-se a um App ID primeiro."),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Text(&'static str, &'static str);

pub mod text {
    use super::Text;

    pub const NAVIGATION: Text = Text("Navigation", "Navegação");
    pub const CURRENT_PAGE: Text = Text("Current page", "Tela atual");
    pub const HOME: Text = Text("Home", "Início");
    pub const SETTINGS: Text = Text("Settings", "Configurações");
    pub const THEME: Text = Text("Theme", "Tema");
    pub const LIGHT: Text = Text("Light", "Claro");
    pub const DARK: Text = Text("Dark", "Escuro");
    pub const LANGUAGE: Text = Text("Language", "Idioma");
    pub const CLOUD_FILES: Text = Text("Cloud files", "Arquivos na nuvem");
    pub const APP_ID: Text = Text("Game App ID", "App ID do jogo");
    pub const APP_ID_EXAMPLE: Text = Text("e.g. 632360", "Ex. 632360");
    pub const APP_ID_HELP: Text = Text(
        "Find the game's App ID on SteamDB.",
        "Encontre o App ID do jogo no SteamDB.",
    );
    pub const INVALID_APP_ID: Text = Text(
        "Enter a numeric App ID greater than zero.",
        "Informe um App ID numérico maior que zero.",
    );
    pub const CONNECT: Text = Text("Connect", "Conectar");
    pub const FIND_GAME: Text = Text("Find by name", "Buscar por nome");
    pub const STORE_SEARCH_TITLE: Text = Text("Find a game on Steam", "Buscar um jogo na Steam");
    pub const GAME_NAME_EXAMPLE: Text = Text("e.g. Portal 2", "Ex. Portal 2");
    pub const SEARCH: Text = Text("Search", "Buscar");
    pub const SEARCHING_STORE: Text = Text("Searching the Steam Store…", "Buscando na Loja Steam…");
    pub const STORE_NO_RESULTS: Text = Text(
        "No games found. Try a different name.",
        "Nenhum jogo encontrado. Tente outro nome.",
    );
    pub const STORE_SEARCH_FAILED: Text = Text(
        "Could not search the Steam Store. Try again.",
        "Não foi possível buscar na Loja Steam. Tente novamente.",
    );
    pub const DISCONNECT: Text = Text("Disconnect", "Desconectar");
    pub const CONNECTING: Text = Text("Connecting to Steam…", "Conectando à Steam…");
    pub const DISCONNECTING: Text = Text("Ending the session…", "Encerrando sessão…");
    pub const DISCONNECTED: Text = Text("Disconnected", "Desconectado");
    pub const CONNECTED: Text = Text("Connected", "Conectado");
    pub const AWAITING_STEAM: Text = Text("Waiting for Steam", "Aguardando Steam");
    pub const CLOUD_DISABLED: Text = Text(
        "Steam Cloud is disabled for the account or the game.",
        "Steam Cloud desativada para a conta ou para o jogo.",
    );
    pub const FILES: Text = Text("Game files", "Arquivos do jogo");
    pub const REFRESH: Text = Text("Refresh", "Atualizar");
    pub const REFRESHING: Text = Text("Refreshing files…", "Atualizando arquivos…");
    pub const FILENAME: Text = Text("Filename", "Nome do arquivo");
    pub const SIZE: Text = Text("Size", "Tamanho");
    pub const MODIFIED: Text = Text("Last modified", "Modificado em");
    pub const IN_CLOUD: Text = Text("In the cloud", "Na nuvem");
    pub const PERSISTED_HELP: Text = Text(
        "Shows whether Steam keeps the file in the cloud.",
        "Indica se a Steam mantém o arquivo na nuvem.",
    );
    pub const YES: Text = Text("Yes", "Sim");
    pub const NO: Text = Text("No", "Não");
    pub const NO_FILES: Text = Text("No files available", "Nenhum arquivo disponível");
    pub const NO_FILES_HELP: Text = Text(
        "If Steam is still syncing the game, wait a moment and refresh.",
        "Se a Steam ainda estiver sincronizando o jogo, tente atualizar em instantes.",
    );
    pub const CONNECT_GAME: Text = Text("Connect to a game", "Conecte um jogo");
    pub const CONNECT_GAME_HELP: Text = Text(
        "Find a game by name or enter its App ID to see its Steam Cloud saves.",
        "Busque um jogo pelo nome ou informe seu App ID para ver os saves da Steam Cloud.",
    );
    pub const DOWNLOAD: Text = Text("Download file", "Baixar arquivo");
    pub const DOWNLOADING: Text = Text("Downloading file…", "Baixando arquivo…");
    pub const SAVE_DIALOG: Text = Text("Save a copy of the file", "Salvar cópia do arquivo");
    pub const DELETE: Text = Text("Delete", "Excluir");
    pub const DELETE_CONFIRMATION: Text = Text("Delete files?", "Excluir arquivos?");
    pub const DELETE_EXPLANATION: Text = Text(
        "Steam removes the local copies and syncs the deletion to the cloud.",
        "A Steam remove as cópias locais e sincroniza a exclusão com a nuvem.",
    );
    pub const DELETE_FILES: Text = Text("Delete files", "Excluir arquivos");
    pub const DELETING: Text = Text("Deleting files…", "Excluindo arquivos…");
    pub const CANCEL: Text = Text("Cancel", "Cancelar");
    pub const CLEAR_SELECTION: Text = Text("Clear selection", "Limpar seleção");
    pub const QUOTA_USED: Text = Text("Quota used", "Cota usada");
    pub const LIST_UPDATED: Text = Text(
        "Steam updated the file list.",
        "Lista atualizada pela Steam.",
    );
    pub const SESSION_ENDED: Text = Text(
        "Disconnected. Steam handles any pending sync.",
        "Sessão desconectada. A Steam gerencia a sincronização pendente.",
    );
    pub const WORKER_CLOSED: Text = Text(
        "The connection to Steam ended. Reopen the app.",
        "A conexão com a Steam foi encerrada. Reabra o aplicativo.",
    );
    pub const REFRESH_FAILED: Text =
        Text("Could not refresh the list.", "Falha ao atualizar a lista.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_unknown_saved_language_defaults_to_english() {
        assert_eq!(Locale::from_preference(None), Locale::English);
        assert_eq!(Locale::from_preference(Some("de")), Locale::English);
    }

    #[test]
    fn saved_brazilian_portuguese_round_trips() {
        let code = Locale::PortugueseBrazil.preference();
        assert_eq!(code, "pt-BR");
        assert_eq!(
            Locale::from_preference(Some(code)),
            Locale::PortugueseBrazil
        );
    }

    #[test]
    fn a_missing_steam_client_error_is_localized_without_sdk_copy() {
        let error = CloudError::Initialization {
            app_id: 480_u32.try_into().unwrap(),
            source: SteamAPIInitError::NoSteamClient("internal SDK message".into()),
        };
        assert_eq!(
            Locale::English.cloud_error(&error),
            "Could not connect to App ID 480. Open Steam and sign in."
        );
        assert_eq!(
            Locale::PortugueseBrazil.cloud_error(&error),
            "Falha ao conectar ao App ID 480. Abra a Steam e entre na sua conta."
        );
    }
}
