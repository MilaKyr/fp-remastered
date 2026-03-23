// creates a string with more secure methods than currently selected
export const getMoreSecureMethod = (authMethod: string) => {
    let start = "More secure methods are:"
    if (authMethod === "Secret Basic") {
        return `${start} Secret POST, Secret JWT, Private JWT`
    } else if (authMethod === "Secret POST") {
        return `${start} Secret JWT, Private JWT`
    } else if (authMethod === "Secret JWT") {
        return `${start} Private JWT`
    }
    return "This is the most secure method";
}

// computes the security level of the current authentication method from 1 to 4
export const getSecurityValue = (authMethod: string) => {
    if (authMethod === "Secret Basic") {
        return 1
    } else if (authMethod === "Secret POST") {
        return 2
    } else if (authMethod === "Secret JWT") {
        return 3
    }
    return 4;
}