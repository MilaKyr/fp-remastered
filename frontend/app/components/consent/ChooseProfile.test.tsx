import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { ChooseProfile } from './ChooseProfile';
import { ApiProfile } from '../types';


jest.mock("next/navigation", () => ({
    useRouter() {
        return {
            prefetch: () => null
        };
    },
    useSearchParams() {
        return {
            get: () => null
        };
    }
}));


describe('ChooseProfile renders', () => {
    it('renders correctly', () => {
        const { container } = renderLight(
            <ChooseProfile
                profiles={[]} onProfileSelect={() => { }} selected={undefined} newBtnClick={() => { }} editBtnClick={() => { }} required={[]} />)
        expect(container).toMatchSnapshot()
    });


    it('shows that no profiles exist title', () => {
        renderLight(
            <ChooseProfile
                profiles={[]} onProfileSelect={() => { }} selected={undefined} newBtnClick={() => { }} editBtnClick={() => { }} required={[]} />)
        const name = screen.getByText('No profiles yet');

        expect(name).toBeVisible()
    });


    it('shows that no profiles exist text', () => {
        renderLight(
            <ChooseProfile
                profiles={[]} onProfileSelect={() => { }} selected={undefined} newBtnClick={() => { }} editBtnClick={() => { }} required={[]} />)
        const txt = screen.getByText('Create a new one...');

        expect(txt).toBeVisible()
    });


})