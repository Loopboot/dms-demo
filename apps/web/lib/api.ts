const API_URL = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080"
const TOKEN_KEY = "dms_access_token"

type ApiErrorBody = {
  error?: string
}

export class ApiError extends Error {
  constructor(
    message: string,
    public readonly status: number
  ) {
    super(message)
    this.name = "ApiError"
  }
}

export type RegisterRequest = {
  name: string
  email: string
  password: string
}

export type RegisterResponse = {
  id: number
  status: "pending"
  message: string
}

export type LoginRequest = {
  email: string
  password: string
}

export type LoginResponse = {
  token: string
  token_type: "Bearer"
}

export type User = {
  id: number
  name: string
  email: string
  role: "admin" | "user"
  status: "pending" | "active"
  created_at: string
  updated_at: string
}

export type Document = {
  id: number
  owner_id: number
  name: string
  object_key: string
  content_type: string
  size_bytes: number
  status: string
  created_at: string
  updated_at: string
}

export type DocumentStatus = {
  id: number
  status: string
  job_status: string | null
  updated_at: string
}

export type UploadTarget = {
  document: Document
  upload_url: string
  method: string
  headers: Record<string, string>
  expires_in_seconds: number
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  let response: Response
  try {
    response = await fetch(`${API_URL}${path}`, {
      ...init,
      headers: {
        "Content-Type": "application/json",
        ...init.headers,
      },
    })
  } catch {
    throw new ApiError(
      "The document service is unavailable. Please try again shortly.",
      0
    )
  }

  const body = (await response.json().catch(() => null)) as
    | ApiErrorBody
    | T
    | null
  if (!response.ok) {
    const message =
      body &&
      typeof body === "object" &&
      "error" in body &&
      typeof body.error === "string"
        ? body.error
        : "The request could not be completed."
    throw new ApiError(message, response.status)
  }

  return body as T
}

export function registerAccount(input: RegisterRequest) {
  return request<RegisterResponse>("/api/auth/register", {
    method: "POST",
    body: JSON.stringify(input),
  })
}

export function login(input: LoginRequest) {
  return request<LoginResponse>("/api/auth/login", {
    method: "POST",
    body: JSON.stringify(input),
  })
}

function authenticatedHeaders(token: string) {
  return { Authorization: `Bearer ${token}` }
}

export function getCurrentUser(token: string) {
  return request<User>("/api/auth/me", {
    headers: authenticatedHeaders(token),
  })
}

export function listUsers(token: string, status?: User["status"]) {
  const query = status ? `?status=${encodeURIComponent(status)}` : ""
  return request<User[]>(`/api/users${query}`, {
    headers: authenticatedHeaders(token),
  })
}

export function setUserActivation(token: string, id: number, active: boolean) {
  return request<User>(`/api/users/${id}/activation`, {
    method: "PATCH",
    headers: authenticatedHeaders(token),
    body: JSON.stringify({ active }),
  })
}

export function listDocuments(token: string) {
  return request<Document[]>("/api/documents", {
    headers: authenticatedHeaders(token),
  })
}

export function initiateUpload(
  token: string,
  name: string,
  contentType: string,
  sizeBytes: number
) {
  return request<UploadTarget>("/api/documents/uploads", {
    method: "POST",
    headers: authenticatedHeaders(token),
    body: JSON.stringify({ name, content_type: contentType, size_bytes: sizeBytes }),
  })
}

export async function uploadFile(
  target: UploadTarget,
  file: File
): Promise<void> {
  const response = await fetch(target.upload_url, {
    method: target.method,
    headers: target.headers,
    body: file,
  })
  if (!response.ok) {
    throw new ApiError("File upload failed", response.status)
  }
}

export function completeUpload(token: string, documentId: number) {
  return request<DocumentStatus>(`/api/documents/${documentId}/complete`, {
    method: "POST",
    headers: authenticatedHeaders(token),
  })
}

export function getDocumentStatus(token: string, documentId: number) {
  return request<DocumentStatus>(`/api/documents/${documentId}/status`, {
    headers: authenticatedHeaders(token),
  })
}

export function saveAccessToken(token: string) {
  localStorage.setItem(TOKEN_KEY, token)
}

export function getAccessToken() {
  return localStorage.getItem(TOKEN_KEY)
}

export function clearAccessToken() {
  localStorage.removeItem(TOKEN_KEY)
}
