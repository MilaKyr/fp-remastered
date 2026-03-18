import '@testing-library/jest-dom'
import { renderLight, renderDark, screen } from '../../test-utils';
import {BluredModal} from './BluredModal';
import { Button } from '@mantine/core';

describe('BluredModal component', () => {
  it('renders on ligh', () => {
    renderLight(<BluredModal opened={true} onClose={()=>{}} title="Test" children={<Button></Button>}/>);

    const component = screen.getByRole('banner');
    expect(component).toBeInTheDocument()
  })
})

describe('BluredModal component', () => {
  it('renders on dark', () => {
    renderDark(<BluredModal opened={true} onClose={()=>{}} title="Test" children={<Button></Button>}/>);

    const component = screen.getByRole('banner');
    expect(component).toBeInTheDocument()
  })
})


