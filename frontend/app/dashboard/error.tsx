'use client'

import { useEffect } from 'react'
import {Error as ErrorComponent} from "@/app/components/Error";

/**
 * Error page
 * @param param0 error and reset function
 * @returns renders the Error 
 */
export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {

  useEffect(() => {
    console.error(error)
  }, [error])

  return (
     <ErrorComponent resetFunc={reset}/>
  )
}