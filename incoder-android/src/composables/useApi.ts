import { useServerHost } from './useServerHost'

export interface AddData {
  name: string
  code: string
  data: string
}

export interface ResData {
  status: string
  message: string
}

export function useApi() {
  const { getServerHost } = useServerHost()

  const apiSendData = async (data: AddData): Promise<ResData> => {
    const host = await getServerHost()
    
    if (!host) {
      return {
        status: 'fail',
        message: '未配置服务器地址'
      }
    }

    try {
      const response = await fetch(`${host}/data`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json'
        },
        body: JSON.stringify(data)
      })
      
      if (!response.ok) {
        return {
          status: 'fail',
          message: '网络请求失败'
        }
      }
      
      return await response.json()
    } catch (e) {
      console.error('Failed to send data:', e)
      return {
        status: 'fail',
        message: '网络请求失败'
      }
    }
  }

  return {
    apiSendData
  }
}
