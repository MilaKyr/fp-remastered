import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '../../../test-utils';
import { LoginHistory } from "./LoginHistory";
import { Button } from '@mantine/core';

describe('ProfilePreview component', () => {

    it('renders correctly', () => {
        const { container } = renderLight( <LoginHistory />)
        expect(container).toMatchSnapshot()
    });

})
