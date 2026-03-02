import wretch, { Wretch, WretchError } from "wretch";


const api = () => {
  return (
    wretch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}`)
      .headers({ "Access-Control-Allow-Origin": "*" })
      .options({ "credentials": "include" })
      .catcher(401, async (error: WretchError, request: Wretch) => {
        window.location.replace("/");
      })
  );
};

export const fetcher = (url: string): Promise<any> => {
  return api().get(url).json();
};
