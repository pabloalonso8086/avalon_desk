import { invoke, isTauri } from "@tauri-apps/api/core";

/** Kind of command (consola, agente). Its name comes from the database and is never translated. */
export type CommandType = {
  id: number;
  name: string;
};

/** Command saved in Settings > Commands. Its text is user data, never translated. */
export type Command = {
  id: number;
  command_type_id: number;
  /** Name of its type. */
  command_type: string;
  command: string;
  /** Sent (Enter pressed) as soon as it is picked in the terminal; if false, only typed. */
  immediately_send: boolean;
};

/** Name of the type of the commands offered in a terminal without Claude Code running. */
export const CONSOLE_COMMAND_TYPE = "consola";
/** Name of the type of the commands offered in a terminal with Claude Code running. */
export const AGENT_COMMAND_TYPE = "agente";

/** Data sent by the command form. */
export type CommandInput = {
  command_type_id: number;
  command: string;
  immediately_send: boolean;
};

/** All command types. Empty outside Tauri. */
export async function listCommandTypes(): Promise<CommandType[]> {
  if (!isTauri()) return [];
  return invoke<CommandType[]>("list_command_types");
}

/** All commands, by type. Empty outside Tauri. */
export async function listCommands(): Promise<Command[]> {
  if (!isTauri()) return [];
  return invoke<Command[]>("list_commands");
}

export async function createCommand(input: CommandInput): Promise<Command> {
  return invoke<Command>("create_command", { input });
}

export async function updateCommand(id: number, input: CommandInput): Promise<Command> {
  return invoke<Command>("update_command", { id, input });
}

export async function deleteCommand(id: number): Promise<void> {
  return invoke<void>("delete_command", { id });
}
