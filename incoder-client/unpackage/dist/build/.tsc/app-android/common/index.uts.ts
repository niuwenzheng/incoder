export function setServerHost(data: string){
	const res = uni.setStorageSync('server-host', data)
	return res
}

export async function getServerHost(){
	const res = await uni.getStorageSync('server-host')
	return res as string
}