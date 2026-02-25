import { invoke } from '@tauri-apps/api/core';
import type { UserData, MessageData } from './types';

/** Connect to SpacetimeDB */
export async function connect(host: string, dbName: string): Promise<string> {
  return invoke<string>('stdb_connect', { host, dbName });
}

/** Disconnect from SpacetimeDB */
export async function disconnect(): Promise<void> {
  return invoke<void>('stdb_disconnect');
}

/** Check if connected */
export async function isConnected(): Promise<boolean> {
  return invoke<boolean>('stdb_is_connected');
}

/** Get current user identity */
export async function getIdentity(): Promise<string> {
  return invoke<string>('stdb_get_identity');
}

/** Get all users */
export async function getUsers(): Promise<UserData[]> {
  return invoke<UserData[]>('stdb_get_users');
}

/** Get online users */
export async function getOnlineUsers(): Promise<UserData[]> {
  return invoke<UserData[]>('stdb_get_online_users');
}

/** Get all messages */
export async function getMessages(): Promise<MessageData[]> {
  return invoke<MessageData[]>('stdb_get_messages');
}

/** Set current user's name */
export async function setName(name: string): Promise<void> {
  return invoke<void>('stdb_set_name', { name });
}

/** Send a message */
export async function sendMessage(content: string): Promise<void> {
  return invoke<void>('stdb_send_message', { content });
}
