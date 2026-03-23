import '@testing-library/jest-dom'
import { cleanSearchParams, isMissing } from './utils'
import { ApiProfile } from '@/app/components/types';

describe('cleanSearchParams', () => {

    it('cleans from prompt', () => {
        const params = new URLSearchParams();
        params.append("a", "b");
        params.append("prompt", "login consent");
        const result = cleanSearchParams(params.toString());
        expect(result).toMatch("a=b")
    });

    it('leaves as it is', () => {
        const params = new URLSearchParams();
        params.append("a", "b");
        params.append("c", "d");
        const result = cleanSearchParams(params.toString());
        expect(result).toMatch("a=b&c=d")
    });

    it('empty params', () => {
        const params = new URLSearchParams();
        const result = cleanSearchParams(params.toString());
        expect(result).toMatch("")
    });
})

describe('isMissing', () => {

    it('nothing is required', () => {
        const profile: ApiProfile = {
            id: "id",
            user_id: "id",
            category: "user_id",
            username: {"id": 1, value: "value1"},
            title: {"id": 2, value: "value1"},
            name: {"id": 3, value: "value1"},
            surname: {"id": 4, value: "value1"},
            gender: {"id": 5, value: "value1"},
            photo: {"id": 6, value: "value1"},
            phone: {"id": 7, value: "value1"},
            email: {"id": 8, value: "value1"},
            date_of_birth: {"id": 9, value: "value1"},
            address: {"id": 10, value : {
                country: "country",
                city: "city",
                street: "street",
                street_number: "street_number",
            }},
            occupation: {"id": 11, value: "value1"},
            company: {"id": 12, value: "value1"},
            full: false,
            sharedWith: []
        }
        const has = isMissing(profile, []);
        expect(!has)
    });

    it('to have missing information', () => {
        const profile: ApiProfile = {
            id: "id",
            user_id: "id",
            category: "user_id",
            username: {"id": 1, value: "value1"},
            title: {"id": 2, value: "value1"},
            name: {"id": 3, value: "value1"},
            surname: {"id": 4, value: "value1"},
            gender: {"id": 5, value: "value1"},
            photo: {"id": 6, value: "value1"},
            phone: {"id": 7, value: "value1"},
            email: null,
            date_of_birth: {"id": 9, value: "value1"},
            address: {"id": 10, value : {
                country: "country",
                city: "city",
                street: "street",
                street_number: "street_number",
            }},
            occupation: {"id": 11, value: "value1"},
            company: {"id": 12, value: "value1"},
            full: false,
            sharedWith: []
        }
        const has = isMissing(profile, ["phone", "email"]);
        expect(has)
    });

    it('requires empty and profile is empty', () => {
        const profile: ApiProfile = {
            id: "id",
            user_id: "id",
            category: "user_id",
            username: null,
            title: null,
            name: null,
            surname: null,
            gender: null,
            photo: null,
            phone: null,
            email: null,
            date_of_birth: null,
            address: null,
            occupation: null,
            company: null,
            sharedWith: []
        }
        const has = isMissing(profile, []);
        expect(!has)
    });
})
