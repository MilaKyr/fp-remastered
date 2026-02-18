import { faker } from '@faker-js/faker';

export interface RandomProfile {
    gender?: string;
    name?: {
        title: string;
        first: string;
        last: string;
    }
    location?: {
        street: {
            number: string;
            name: string;
        },
        city: string;
        country: string;
    },
    email?: string;
    login?: {
        username: string;
    },
    dob?: {
        date: string;
    };
    phone?: string;
    picture?: {
        thumbnail: string;
    },
    company?: string;
    occupation?: string;

}
function female(): boolean {
    return Math.random() >= 0.5
}

export async function randomUser(incFields: string[]): Promise<RandomProfile | undefined> {
    const gender = female() ? "female" : "male";
    let toInclude = incFields.join(",");
    let response = await fetch(`https://randomuser.me/api/?gender=${gender}&inc=${toInclude}`,
        {   method: "GET",
            headers: {
                "Access-Control-Allow-Origin": "https://randomuser.me/api",
            
            },
            mode: "no-cors"
        }
    );

    try {

        let data: {results: [RandomProfile]} = await response.json();
        if (data.results.length > 0) {
            return data.results[0];
        }

    } catch (err) {
        const fields = new Set(incFields);
        const firstName = faker.person.firstName(gender);
        const lastName = faker.person.lastName(gender);

        let portrait = faker.image.personPortrait({ sex: gender, size: 128 });
        const response = await fetch(portrait);
        let file = await response.blob();
        let arrayBuffer = await file.arrayBuffer();
        const portrait_str = Buffer.from(arrayBuffer).toString("base64");
        let result: RandomProfile = {};
        
        if (fields.has("gender")) {
            result.gender = gender;
        }
        if (fields.has("name")) {
            result.name = {
                title: faker.person.prefix(gender),
                first: firstName,
                last: lastName,
            };
        }
        if (fields.has("location")) {
            result.location = {
                street: {
                    number: faker.location.buildingNumber(),
                    name: faker.location.street(),
                },
                city: faker.location.city(),
                country: faker.location.country(),
            };
        }
        if (fields.has("email")) {
            result.email = faker.internet.email({firstName: firstName, lastName: lastName});
        }
        if (fields.has("login")) {
            result.login = {username: faker.internet.username({firstName: firstName, lastName: lastName})};
        }
        if (fields.has("dob")) {
            result.dob = {
                date: faker.date.birthdate().toDateString()
            };
        }
        if (fields.has("phone")) {
            result.phone = faker.phone.number({ style: 'international' });
        }
        if (fields.has("picture")) {
            result.picture = {
                thumbnail: portrait_str
            };
        }
        return result;
    }
}