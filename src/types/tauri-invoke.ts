import {
  ClipboardResponse,
  ClipboardWhere,
  ClipboardWithRelations,
  CustomCommand,
  DatabaseInfo,
  DecryptEvent,
  Devices,
  Hotkey,
  SearchEvent,
  Settings,
  SyncStatus,
  TextMatcher,
} from ".";
import { Channel } from "@tauri-apps/api/core";
import {
  ClipboardType,
  FolderLocation,
  PasswordAction,
  WebWindow,
} from "./enums";

export enum InvokeCommand {
  // Clipboard commands
  GetClipboards = "get_clipboards",
  DeleteClipboard = "delete_clipboard",
  StarClipboard = "star_clipboard",
  RenameClipboard = "rename_clipboard",
  GetClipboard = "get_clipboard",
  UpdateClipboardContent = "update_clipboard_content",
  CopyClipboard = "copy_clipboard",
  ClearClipboards = "clear_clipboards",
  SaveClipboardImage = "save_clipboard_image",
  SearchClipboards = "search_clipboards",

  // Hotkey commands
  GetHotkeys = "get_hotkeys",
  UpdateHotkey = "update_hotkey",
  ResetHotkey = "reset_hotkey",
  StopHotkeys = "stop_hotkeys",
  GetKeyboardLayout = "get_keyboard_layout",

  // Settings commands
  GetSettings = "get_settings",
  UpdateSettings = "update_settings",
  ChangeSettingsTextMatchers = "change_settings_text_matchers",
  ChangeSettingsCommands = "change_settings_commands",
  RunCustomCommand = "run_custom_command",
  ToggleAutostart = "toggle_autostart",
  ChangeClipboardDbLocation = "change_clipboard_db_location",
  ResetClipboardDbLocation = "reset_clipboard_db_location",
  GetOs = "get_os",

  // Window commands
  OpenNewWindow = "open_new_window",
  OpenBrowserUrl = "open_browser_url",
  ExitApp = "exit_app",
  OpenFolder = "open_folder",

  // Sync commands
  SyncAuthenticateToggle = "sync_authenticate_toggle",
  SyncLimitChange = "sync_limit_change",
  SyncStatus = "sync_status",
  GetDevices = "get_devices",
  SyncDisconnect = "sync_disconnect",
  SyncReconnect = "sync_reconnect",

  // Cipher commands
  EnableEncryption = "enable_encryption",
  DisableEncryption = "disable_encryption",
  DisableEncryptionStream = "disable_encryption_stream",
  PasswordUnlock = "password_unlock",
  PasswordUnlockStream = "password_unlock_stream",

  // App info commands
  GetAppVersion = "get_app_version",
  CheckUpdate = "check_update",
  InstallUpdate = "install_update",
  GetDbInfo = "get_db_info",
  GetDbPath = "get_db_path",
  GetConfigPath = "get_config_path",
}

export interface TauriInvokeCommands {
  // Clipboard commands
  [InvokeCommand.GetClipboards]: {
    args: ClipboardWhere;
    return: ClipboardResponse;
  };
  [InvokeCommand.DeleteClipboard]: {
    args: { id: number };
    return: void;
  };
  [InvokeCommand.StarClipboard]: {
    args: { id: number; star: boolean };
    return: boolean;
  };
  [InvokeCommand.RenameClipboard]: {
    args: { id: number; name: string | null };
    return: boolean;
  };
  [InvokeCommand.GetClipboard]: {
    args: { id: number };
    return: ClipboardWithRelations;
  };
  [InvokeCommand.UpdateClipboardContent]: {
    args: { id: number; name: string | null; data: string };
    return: boolean;
  };
  [InvokeCommand.CopyClipboard]: {
    args: { id: number; type?: ClipboardType | null };
    return: boolean;
  };
  [InvokeCommand.ClearClipboards]: {
    args: { type?: ClipboardType | null };
    return: void;
  };
  [InvokeCommand.SaveClipboardImage]: {
    args: { id: number };
    return: void;
  };
  [InvokeCommand.SearchClipboards]: {
    args: {
      search?: string;
      star?: boolean;
      img?: boolean;
      onChunk: Channel<SearchEvent>;
    };
    return: void;
  };

  // Hotkey commands
  [InvokeCommand.GetHotkeys]: {
    args: undefined;
    return: Hotkey[];
  };
  [InvokeCommand.UpdateHotkey]: {
    args: { hotkey: Hotkey };
    return: boolean;
  };
  [InvokeCommand.ResetHotkey]: {
    args: { hotkey: Hotkey };
    return: Hotkey;
  };
  [InvokeCommand.StopHotkeys]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.GetKeyboardLayout]: {
    args: undefined;
    return: Record<string, string>;
  };

  // Settings commands
  [InvokeCommand.GetSettings]: {
    args: undefined;
    return: Settings;
  };
  [InvokeCommand.UpdateSettings]: {
    args: { settings: Settings };
    return: void;
  };
  [InvokeCommand.ChangeSettingsTextMatchers]: {
    args: { textMatchers: TextMatcher[] };
    return: TextMatcher[];
  };
  [InvokeCommand.ChangeSettingsCommands]: {
    args: { commands: CustomCommand[] };
    return: CustomCommand[];
  };
  [InvokeCommand.RunCustomCommand]: {
    args: { command: CustomCommand };
    return: string;
  };
  [InvokeCommand.ToggleAutostart]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.ChangeClipboardDbLocation]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.ResetClipboardDbLocation]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.GetOs]: {
    args: undefined;
    return: string;
  };

  // Window commands
  [InvokeCommand.OpenNewWindow]: {
    args: { windowName: WebWindow; title?: string };
    return: void;
  };
  [InvokeCommand.OpenBrowserUrl]: {
    args: { url: string };
    return: void;
  };
  [InvokeCommand.ExitApp]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.OpenFolder]: {
    args: { location: FolderLocation };
    return: void;
  };

  // Sync commands
  [InvokeCommand.SyncAuthenticateToggle]: {
    args: undefined;
    return: boolean;
  };
  [InvokeCommand.SyncLimitChange]: {
    args: { syncLimit: number };
    return: Settings;
  };
  [InvokeCommand.SyncStatus]: {
    args: undefined;
    return: SyncStatus;
  };
  [InvokeCommand.GetDevices]: {
    args: undefined;
    return: Devices;
  };
  [InvokeCommand.SyncDisconnect]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.SyncReconnect]: {
    args: undefined;
    return: boolean;
  };

  // Cipher commands
  [InvokeCommand.EnableEncryption]: {
    args: { password: string; confirmPassword: string };
    return: void;
  };
  [InvokeCommand.DisableEncryption]: {
    args: { password: string };
    return: void;
  };
  [InvokeCommand.DisableEncryptionStream]: {
    args: { password: string; onChunk: Channel<DecryptEvent> };
    return: void;
  };
  [InvokeCommand.PasswordUnlock]: {
    args: { password: string; action: PasswordAction };
    return: void;
  };
  [InvokeCommand.PasswordUnlockStream]: {
    args: { password: string; onChunk: Channel<DecryptEvent> };
    return: void;
  };

  // App info commands
  [InvokeCommand.GetAppVersion]: {
    args: undefined;
    return: string;
  };
  [InvokeCommand.CheckUpdate]: {
    args: undefined;
    return: { version: string; installable: boolean } | null;
  };
  [InvokeCommand.InstallUpdate]: {
    args: undefined;
    return: void;
  };
  [InvokeCommand.GetDbInfo]: {
    args: undefined;
    return: DatabaseInfo;
  };
  [InvokeCommand.GetDbPath]: {
    args: undefined;
    return: string;
  };
  [InvokeCommand.GetConfigPath]: {
    args: undefined;
    return: string;
  };
}
