import { getServerHost } from "../common";

export interface AddData {
	name : string;
	code : string;
	data : string;
}
export type ResData = {
	status : string;
	message : string;
}


export async function apiSendData(data : any) : Promise<ResData> {
	const host = await getServerHost()
	return new Promise<ResData>((res, rej) => {
		uni.request<ResData>({
			url: `${host}/data`,
			data,
			method: 'POST',
			success: (e : RequestSuccess<ResData>) => {
				e.data instanceof ResData
				if(e.data === null){
					return res({
						status: 'fail',
						message: '1'
					})
				}
				const uData = e.data;
				
				res(uData)
			},
			fail: (e : any) => {
				rej(e)
			},
		})
	})

}