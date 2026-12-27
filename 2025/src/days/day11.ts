// Day 11: Reactor
interface Device {
    id: string;
    connectedList: string[];
    connectedTo: Device[];
}

interface PathState {
    requiredDevicesFound: Set<string>;
    cache: Map<string, number>;
}

function day_11_parser(data: string): Map<string, Device> {

    const devices = data.split('\n').map(line => {
        const [id, connections] = line.split(':').map(s => s.trim());
        const device: Device = { id, connectedList: connections ? connections.split(' ').map(s => s.trim()) : [], connectedTo: [] };
        return device;
    });

    // Insert endpoint device
    devices.push({ id: 'out', connectedList: [], connectedTo: [] });

    const deviceMap: Map<string, Device> = new Map();
    for (const device of devices) {
        deviceMap.set(device.id, device);
    }

    // Resolve connections
    for (const device of devices) {
        for (const connId of device.connectedList) {
            if (deviceMap.has(connId)) {
                device.connectedTo.push(deviceMap.get(connId)!);
            }
        }
    }

    return deviceMap;
}

function day_11_traverse(currentDevice: Device, requiredDevices: string[], state: PathState): number {

    if (state.cache.has(currentDevice.id + '|' + Array.from(state.requiredDevicesFound).sort().join(','))) {
        return state.cache.get(currentDevice.id + '|' + Array.from(state.requiredDevicesFound).sort().join(','))!;
    }

    if (currentDevice.id === 'out') {
        if (requiredDevices.every(deviceId => state.requiredDevicesFound.has(deviceId))) {
            return 1;
        } else {
            return 0;
        }
    }

    let pathCount = 0;
    const newState = { ...state };
    if (requiredDevices.includes(currentDevice.id)) {
        newState.requiredDevicesFound = new Set(newState.requiredDevicesFound);
        newState.requiredDevicesFound.add(currentDevice.id);
    }
    for (const nextDevice of currentDevice.connectedTo) {
        pathCount += day_11_traverse(nextDevice, requiredDevices, newState);
    }

    state.cache.set(currentDevice.id + '|' + Array.from(state.requiredDevicesFound).sort().join(','), pathCount);

    return pathCount;
}

export function day_11_1(data: string): number {
    const deviceMap = day_11_parser(data);
    const startDevice = deviceMap.get('you')!;
    return day_11_traverse(startDevice, [], { requiredDevicesFound: new Set(), cache: new Map() });
}

export function day_11_2(data: string): number {
    const deviceMap = day_11_parser(data);
    const startDevice = deviceMap.get('svr')!;
    return day_11_traverse(startDevice, ['dac', 'fft'], { requiredDevicesFound: new Set(), cache: new Map() });
}
