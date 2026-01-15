import { ref } from 'vue'

const serverHost = ref('')

export function useServerHost() {
  const getServerHost = async (): Promise<string> => {
    if (window.__TAURI__) {
      try {
        const result = await window.__TAURI__.core.invoke.get_server_host()
        serverHost.value = result as string
        return serverHost.value
      } catch (e) {
        console.error('Failed to get server host:', e)
        return ''
      }
    }
    
    const stored = localStorage.getItem('server-host')
    serverHost.value = stored || ''
    return serverHost.value
  }

  const setServerHost = async (host: string): Promise<boolean> => {
    serverHost.value = host
    
    if (window.__TAURI__) {
      try {
        return await window.__TAURI__.core.invoke.set_server_host(host)
      } catch (e) {
        console.error('Failed to set server host:', e)
        return false
      }
    }
    
    localStorage.setItem('server-host', host)
    return true
  }

  return {
    serverHost,
    getServerHost,
    setServerHost
  }
}
