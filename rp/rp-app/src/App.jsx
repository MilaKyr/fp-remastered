import React from "react";
import { Routes, Route } from "react-router";
import { Link, useSearchParams } from "react-router-dom";
import { decryptData } from "./utils";

function App() {
  return (
    <main>
      <header className="bg-gray-900">
        <nav aria-label="Global" className="mx-auto flex max-w-7xl items-center justify-between p-6 lg:px-8">
          <Link className="text-md/6 font-semibold text-white" to="/">Home</Link>
          <Link className="text-md/6 font-semibold text-white" to="/about">About Me</Link>
        </nav>
      </header>
      <Routes>
        <Route path="/" element={<Home />} />
        <Route path="/about" element={<About />} />
        <Route path="*" element={<NotFound />} />
      </Routes>

    </main>
  );
}

function Home() {

  function handleClick() {
    fetch(`${import.meta.env.VITE_BACKEND_URL}/api/data`, {
      method: "GET"
    })
      .then(res => res.json())
      .then(data => {
        window.location.href = data.authUrl;
      });
  }

  return (
    <div className="h-dvh bg-white dark:bg-gray-800">
      <div className="flex flex-col justify-center px-6 py-12 lg:px-8">
        <div className="sm:mx-auto sm:w-full sm:max-w-sm">
          <img
            alt="Snoop Corp LLC."
            src="logoipsum-392.png"
            className="mx-auto h-20 w-auto"
          />
          <h1 className="mt-10 text-center text-4xl font-bold tracking-tight text-white">Welcome to Snoop Corp!</h1>

          <h3 className="mt-10 text-center text-2xl  tracking-tight text-white">Sign in with</h3>
        </div>
        <button type="button"
          onClick={handleClick}

          className="mt-10 sm:mx-auto text-white items-center rounded-md bg-[#191919] hover:bg-[#191919]/90 focus:ring-4 focus:outline-none focus:ring-[#191919]/50 box-border border border-transparent font-medium leading-5 rounded-base text-sm px-4 py-2.5 text-center inline-flex items-center dark:hover:bg-black-50 dark:focus:ring-[#191919]/55">
          <img
            alt="Snoop Corp LLC."
            src="logoHorisontal-1.png"
            className="mx-auto h-10 w-auto px-3"
          />
        </button>

      </div>
    </div>
  )
}




function About({ children, ...rest }) {
  const [searchParams, _] = useSearchParams();
  const [user, setUser] = React.useState();
  const [component, setComponent] = React.useState("user");

  const getName = () => {
    if (user.user_data.name) {
      return user.user_data.name_decoded;
    }
    if (user.user_data.username) {
      return user.user_data.username_decoded;
    }
    if (user.user_data.surname) {
      return user.user_data.surname_decoded;
    }
    return "Anonymious";
  }



  React.useEffect(() => {
    async function init() {
      const id = searchParams.get("id");
      if (id) {
        const res = fetch(`${import.meta.env.VITE_BACKEND_URL}/api/me/${id}`, {
          method: "GET"
        });
        import.meta.env.VITE_BACKEND_URL
        const data = await (await res).json();
        data.user.user_data = await decryptData(data.user.user_data, data.user.token_response.key, import.meta.env.VITE_MY_KEY);
        data.user.id_token_decoded = await decryptData(data.user.id_token_decoded, data.user.token_response.key, import.meta.env.VITE_MY_KEY);
        setUser(data.user);
      }
    }
    init();
  }, [])



  return (user) ? (
    <div className="h-full bg-gray-800">
      <div className="mx-auto max-w-7xl items-center justify-center">
        <h1 className="text-center text-2xl/9 font-bold tracking-tight text-white py-6 pb-10">👋 Hello, {getName()}</h1>
        <div className="flex border-b border-slate-700">
          <label className="flex-1 cursor-pointer group">
            <input type="radio" name="tab" className="peer hidden" checked={component === "user"} onChange={() => setComponent("user")} />
            <div className="py-4 px-6 text-center font-medium text-slate-400 group-hover:text-primary-400 peer-checked:bg-slate-700 peer-checked:text-primary-400 peer-checked:border-b-2 peer-checked:border-primary-400 transition-all duration-200 flex items-center justify-center gap-2">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" fill="currentColor" className="bi bi-person-circle" viewBox="0 0 16 16">
                <path d="M11 6a3 3 0 1 1-6 0 3 3 0 0 1 6 0" />
                <path fillRule="evenodd" d="M0 8a8 8 0 1 1 16 0A8 8 0 0 1 0 8m8-7a7 7 0 0 0-5.468 11.37C3.242 11.226 4.805 10 8 10s4.757 1.225 5.468 2.37A7 7 0 0 0 8 1" />
              </svg>
              Data you shared
            </div>
          </label>

          <label className="flex-1 cursor-pointer group">
            <input type="radio" name="tab" className="peer hidden" checked={component === "id"} onChange={() => setComponent("id")} />
            <div className="py-4 px-6 text-center font-medium text-slate-400 group-hover:text-primary-400 peer-checked:bg-slate-700 peer-checked:text-primary-400 peer-checked:border-b-2 peer-checked:border-primary-400 transition-all duration-200 flex items-center justify-center gap-2">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" fill="currentColor" className="bi bi-person-vcard" viewBox="0 0 16 16">
                <path d="M5 8a2 2 0 1 0 0-4 2 2 0 0 0 0 4m4-2.5a.5.5 0 0 1 .5-.5h4a.5.5 0 0 1 0 1h-4a.5.5 0 0 1-.5-.5M9 8a.5.5 0 0 1 .5-.5h4a.5.5 0 0 1 0 1h-4A.5.5 0 0 1 9 8m1 2.5a.5.5 0 0 1 .5-.5h3a.5.5 0 0 1 0 1h-3a.5.5 0 0 1-.5-.5" />
                <path d="M2 2a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2zM1 4a1 1 0 0 1 1-1h12a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H8.96q.04-.245.04-.5C9 10.567 7.21 9 5 9c-2.086 0-3.8 1.398-3.984 3.181A1 1 0 0 1 1 12z" />
              </svg>
              ID information
            </div>
          </label>

          <label className="flex-1 cursor-pointer group">
            <input type="radio" name="tab" className="peer hidden" checked={component === "access"} onChange={() => setComponent("access")} />
            <div className="py-4 px-6 text-center font-medium text-slate-400 group-hover:text-primary-400 peer-checked:bg-slate-700 peer-checked:text-primary-400 peer-checked:border-b-2 peer-checked:border-primary-400 transition-all duration-200 flex items-center justify-center gap-2">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" fill="currentColor" className="bi bi-shield-lock-fill" viewBox="0 0 16 16">
                <path fillRule="evenodd" d="M8 0c-.69 0-1.843.265-2.928.56-1.11.3-2.229.655-2.887.87a1.54 1.54 0 0 0-1.044 1.262c-.596 4.477.787 7.795 2.465 9.99a11.8 11.8 0 0 0 2.517 2.453c.386.273.744.482 1.048.625.28.132.581.24.829.24s.548-.108.829-.24a7 7 0 0 0 1.048-.625 11.8 11.8 0 0 0 2.517-2.453c1.678-2.195 3.061-5.513 2.465-9.99a1.54 1.54 0 0 0-1.044-1.263 63 63 0 0 0-2.887-.87C9.843.266 8.69 0 8 0m0 5a1.5 1.5 0 0 1 .5 2.915l.385 1.99a.5.5 0 0 1-.491.595h-.788a.5.5 0 0 1-.49-.595l.384-1.99A1.5 1.5 0 0 1 8 5" />
              </svg>
              Access tokens
            </div>
          </label>
        </div>
        <div className="flex flex-col px-6 py-12 lg:px-8 items-center justify-between">
          {component === "access" ? (
            <div className="max-w-5xl">
              <div className="px-4 sm:px-0">
                <h3 className="text-base/7 font-semibold text-white">Access, refresh and ID tokens</h3>
                <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 ">Response from the /token endpoint</p>
              </div>
              <div className="px-3 py-4  mb-10 ring-1  inset-shadow-xl inset-shadow-indigo-500  shadow-lg shadow-cyan-500/50">
                <dl className="divide-y divide-white/10">
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Access token</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.token_response.access_token}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Refresh token</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.token_response.refresh_token}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0 " >
                    <dt className="text-sm/6 font-medium text-gray-100">ID token (raw)</dt>
                    <dd className=" text-sm/6 text-gray-300 break-all">{user.token_response.id_token}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Expires in </dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.token_response.expires_in.secs}</dd>
                  </div>
                </dl>
              </div>

            </div>
          ) : component === "id" ? (
            <div className="max-w-3xl h-full bg-gray-800">
              <div className="px-4 py-5 sm:px-0">
                <h3 className="text-base/7 font-semibold text-white">Verified ID token</h3>
              </div>
              <div className="px-3 py-4 ring-1  inset-shadow-xl inset-shadow-indigo-500  shadow-lg shadow-cyan-500/50">
                <dl className="divide-y divide-white/10">
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Audience</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.aud}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Issuer</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.iss}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Subject</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0 break-all">{user.id_token_decoded.sub}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Last authentication</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{new Date(user.id_token_decoded.auth_time * 1000).toLocaleString("en-GB")}</dd>
                  </div>
                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Issued</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{new Date(user.id_token_decoded.iat * 1000).toLocaleString("en-GB")}</dd>
                  </div>

                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Expired</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{new Date(user.id_token_decoded.exp * 1000).toLocaleString("en-GB")}</dd>
                  </div>

                  <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Nonce
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">if was present</p>
                    </dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.nonce}</dd>
                  </div>

                  {user.id_token_decoded.photo_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Photo</dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">
                      <img className="inline-block size-24 rounded-full ring-2 ring-gray-900 outline -outline-offset-1 outline-white/10" src={`data:image/jpeg;base64,${user.id_token_decoded.photo_decoded}`} /></dd>
                  </div>)}

                  {user.id_token_decoded.username_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Username
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.username_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.username}</p></dd>
                  </div>)}


                  {user.id_token_decoded.email_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Email
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.email_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.email}</p></dd>
                  </div>)}

                  {user.id_token_decoded.title_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Title
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.title_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.title}</p></dd>
                  </div>)}

                  {user.id_token_decoded.name_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Name
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.name_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.name}</p></dd>
                  </div>)}

                  {user.id_token_decoded.surname_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Surname
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.surname_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.surname}</p></dd>
                  </div>)}

                  {user.id_token_decoded.gender_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Gender
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0  break-all">{user.id_token_decoded.gender_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.gender}</p></dd>
                  </div>)}

                  {user.id_token_decoded.date_of_birth_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Date of birth
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.date_of_birth_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.date_of_birth}</p></dd>
                    </div>)}

                  {user.id_token_decoded.phone_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Phone
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.phone_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.phone}</p></dd>
                    </div>)}

                  {user.id_token_decoded.occupation_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Occupation
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.occupation_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.occupation}</p></dd>
                    </div>)}

                  {user.id_token_decoded.company_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Company
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.company_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.company}</p></dd>
                    </div>)}

                  {user.id_token_decoded.address && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Address</dt>
                    </div>
                  )}

                  {user.id_token_decoded.address && user.id_token_decoded.address.country_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Country
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.address.country_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.address.country}</p></dd>
                    </div>)}

                  {user.id_token_decoded.address && user.id_token_decoded.address.city_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">City
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.address.city_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.address.city}</p></dd>
                    </div>)}

                  {user.id_token_decoded.address && user.id_token_decoded.address.street_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Stree name
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.address.street_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.address.street}</p></dd>
                    </div>)}

                  {user.id_token_decoded.address && user.id_token_decoded.address.street_number_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Street number
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.id_token_decoded.address.street_number_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.address.street_number}</p></dd>
                    </div>)}
                </dl>
              </div>
            </div>
          ) : (
            <div className="max-w-3xl h-full">
              <div className="px-4 py-5 sm:px-0">
                <h3 className="text-base/7 font-semibold text-white">User info</h3>
                <p className="mt-1 max-w-2xl text-sm/6 text-gray-400">Response from the /userinfo endpoint</p>
              </div>

              <div className="px-3 py-4 ring-1 inset-shadow-xl inset-shadow-indigo-500  shadow-lg shadow-cyan-500/50">
                <dl className="divide-y divide-white/10">

                  {user.user_data.photo_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Photo</dt>
                    <dd className="mt-1 text-sm/6 text-gray-400 sm:col-span-2 sm:mt-0">
                      <img className="inline-block size-24 rounded-full ring-2 ring-gray-900 outline -outline-offset-1 outline-white/10" src={`data:image/jpeg;base64,${user.user_data.photo_decoded}`} /></dd>
                  </div>)}

                  {user.user_data.title_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Title
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.title_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.title}</p></dd>
                  </div>)}


                  {user.user_data.name_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Name
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.name_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.name}</p></dd>
                  </div>)}

                  {user.user_data.surname_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Surname
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.surname_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.surname}</p></dd>
                  </div>)}

                  {user.user_data.username_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Username
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.username_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.username}</p></dd>
                  </div>)}

                  {user.user_data.email_decoded && (<div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                    <dt className="text-sm/6 font-medium text-gray-100">Email
                      <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                    <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.email_decoded}
                      <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.id_token_decoded.email}</p></dd>
                  </div>)}

                  {user.user_data.gender_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Gender
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.gender_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.gender}</p></dd>
                    </div>)}

                  {user.user_data.date_of_birth_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Date of birth
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.date_of_birth_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.date_of_birth}</p></dd>
                    </div>)}

                  {user.user_data.phone_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Phone
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.phone_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.phone}</p></dd>
                    </div>)}

                  {user.user_data.occupation_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Occupation
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.occupation_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.occupation}</p></dd>
                    </div>)}

                  {user.user_data.company_decoded && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Company
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.company_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.company}</p></dd>
                    </div>)}

                  {user.user_data.address && (
                    <div className="px-4 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Address</dt>
                    </div>

                  )}

                  {user.user_data.address && user.user_data.address.country_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Country
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.address.country_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.address.country}</p></dd>
                    </div>)}

                  {user.user_data.address && user.user_data.address.city_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">City
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.address.city_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.address.city}</p></dd>
                    </div>)}

                  {user.user_data.address && user.user_data.address.street_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Stree name
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.address.street_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.address.street}</p></dd>
                    </div>)}

                  {user.user_data.address && user.user_data.address.street_number_decoded && (
                    <div className="px-4 mx-7 py-6 sm:grid sm:grid-cols-3 sm:gap-4 sm:px-0">
                      <dt className="text-sm/6 font-medium text-gray-100">Street number
                        <p className="mt-1 max-w-2xl text-sm/6 text-gray-400 text-xs">decoded from</p></dt>
                      <dd className="mt-1 text-sm/6 text-gray-300 sm:col-span-2 sm:mt-0">{user.user_data.address.street_number_decoded}
                        <p className="mt-1 text-sm/6 text-gray-400 sm:mt-0 text-xs break-all">{user.user_data.address.street_number}</p></dd>
                    </div>)}

                </dl>
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  ) : (
    <div className="h-dvh bg-white dark:bg-gray-800">
      <div className="flex flex-col justify-center px-6 py-12 lg:px-8">
        <div className="sm:mx-auto sm:w-full sm:max-w-sm">
          <img
            alt="Relying Party"
            src="keenthemes-website-6482988_1280.png"
            className="mx-auto h-25 w-auto"
          />
          <h1 className="mt-10 text-center text-2xl/9 font-bold tracking-tight text-white">You must be logged in to view this page</h1>
        </div>
        <Link
          className="mt-10 sm:mx-auto text-white text-lg items-center rounded-md focus:ring-4 focus:outline-none focus:ring-[#0f1419]/50 box-border border border-transparent font-medium leading-5 rounded-base text-sm px-4 py-2.5 text-center inline-flex items-center dark:hover:bg-black-50 dark:focus:ring-[#24292F]/55"
          to="/">
          <div className="px-2">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" fill="currentColor" className="bi bi-arrow-left" viewBox="0 0 16 16">
              <path fillRule="evenodd" d="M15 8a.5.5 0 0 0-.5-.5H2.707l3.147-3.146a.5.5 0 1 0-.708-.708l-4 4a.5.5 0 0 0 0 .708l4 4a.5.5 0 0 0 .708-.708L2.707 8.5H14.5A.5.5 0 0 0 15 8" />
            </svg>
          </div>
          Back
        </Link>
      </div>
    </div>
  )

}


const NotFound = () => {
  return (
    <div>
      <h1>404 Page</h1>
      <p>The page you are trying to access does not exist</p>
    </div>
  );
};

export default App;
